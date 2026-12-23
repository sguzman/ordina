//! EL07 metered tariffs and explicit cash settlement for electrical service.
use super::protection::ProtectionWorld;
use super::service::{BuildingService, DeviceId, DeviceService, ServiceError, ServiceReport};
use super::BusId;
use crate::economy::{AccountId, Action, Command, CommandId, Economy, Outcome, Reject};
use crate::physical::buildings::PortId;
use std::collections::BTreeMap;

const MAX_EVENTS: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tariff {
    pub period_hours: u8,
    pub threshold_wh: u64,
    pub rate: u64,
    pub excess_rate: u64,
    pub grace_periods: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub account: AccountId,
    /// Lower values receive scarce supply first. Ties use port ID.
    pub priority: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BillingError {
    InvalidConfig,
    InvalidReading,
    PeriodBoundary,
    UnknownAccount,
    InvalidPayment,
    Overflow,
    JournalFull,
    InvalidSnapshot,
    Cash(Reject),
    Service(ServiceError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invoice {
    pub period: u64,
    pub account: AccountId,
    pub wh: u64,
    pub charge: u64,
    pub unpaid: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Reading {
        hours: u8,
        wh: BTreeMap<PortId, u64>,
    },
    Close,
    Payment {
        id: CommandId,
        account: AccountId,
        amount: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Billing {
    tariff: Tariff,
    bindings: BTreeMap<PortId, Binding>,
    ratings: BTreeMap<PortId, u64>,
    utility: AccountId,
    opening: BTreeMap<AccountId, u64>,
    cash: Economy,
    period: u64,
    elapsed: u8,
    meters: BTreeMap<PortId, u64>,
    invoices: Vec<Invoice>,
    events: Vec<Event>,
    payments: BTreeMap<CommandId, (AccountId, u64)>,
}

impl Billing {
    /// Accounts are explicitly funded opening balances. The utility is a separate account.
    pub fn new(
        tariff: Tariff,
        service: &BuildingService,
        bindings: BTreeMap<PortId, Binding>,
        utility: AccountId,
        accounts: &[(AccountId, u64)],
    ) -> Result<Self, BillingError> {
        if !(1..=24).contains(&tariff.period_hours)
            || tariff.grace_periods == 0
            || bindings.len() != service.ratings().len()
            || bindings.keys().ne(service.ratings().keys())
        {
            return Err(BillingError::InvalidConfig);
        }
        let cash = Economy::multi_genesis(accounts, &[]).map_err(BillingError::Cash)?;
        if cash.cash(utility).is_none()
            || bindings
                .values()
                .any(|b| b.account == utility || cash.cash(b.account).is_none())
        {
            return Err(BillingError::InvalidConfig);
        }
        Ok(Self {
            tariff,
            bindings,
            ratings: service.ratings().clone(),
            utility,
            opening: accounts.iter().copied().collect(),
            cash,
            period: 0,
            elapsed: 0,
            meters: BTreeMap::new(),
            invoices: Vec::new(),
            events: Vec::new(),
            payments: BTreeMap::new(),
        })
    }

    pub fn cash(&self) -> &Economy {
        &self.cash
    }
    pub fn invoices(&self) -> &[Invoice] {
        &self.invoices
    }
    pub fn period(&self) -> u64 {
        self.period
    }
    pub fn elapsed(&self) -> u8 {
        self.elapsed
    }
    pub fn connected(&self, account: AccountId) -> bool {
        self.invoices.iter().all(|i| {
            i.account != account
                || i.unpaid == 0
                || self.period.saturating_sub(i.period) < self.tariff.grace_periods
        })
    }
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    fn room(&self) -> Result<(), BillingError> {
        if self.events.len() >= MAX_EVENTS {
            Err(BillingError::JournalFull)
        } else {
            Ok(())
        }
    }

    fn reading(&mut self, hours: u8, wh: BTreeMap<PortId, u64>) -> Result<(), BillingError> {
        self.room()?;
        if hours == 0 || hours > self.tariff.period_hours - self.elapsed {
            return Err(BillingError::PeriodBoundary);
        }
        if wh.keys().ne(self.ratings.keys()) {
            return Err(BillingError::InvalidReading);
        }
        let mut next = self.meters.clone();
        for (&port, &amount) in &wh {
            let cap = self.ratings[&port]
                .checked_mul(u64::from(hours))
                .ok_or(BillingError::Overflow)?;
            if amount > cap || (!self.connected(self.bindings[&port].account) && amount != 0) {
                return Err(BillingError::InvalidReading);
            }
            let total = next.entry(port).or_default();
            *total = total.checked_add(amount).ok_or(BillingError::Overflow)?;
        }
        self.meters = next;
        self.elapsed += hours;
        self.events.push(Event::Reading { hours, wh });
        Ok(())
    }

    /// Serve and meter atomically. Disconnected requests remain visible as unmet device demand.
    /// Flow describes the eligible network load. A period boundary must be closed explicitly.
    pub fn serve(
        &mut self,
        service: &BuildingService,
        protection: &mut ProtectionWorld,
        hours: u8,
        supply: &BTreeMap<BusId, u64>,
        duty: &BTreeMap<DeviceId, u16>,
    ) -> Result<ServiceReport, BillingError> {
        if service.ratings() != &self.ratings {
            return Err(BillingError::InvalidConfig);
        }
        if duty
            .iter()
            .any(|(id, &d)| !service.devices().contains_key(id) || d > 1000)
        {
            return Err(BillingError::Service(ServiceError::InvalidDuty));
        }
        if hours == 0 || hours > self.tariff.period_hours - self.elapsed {
            return Err(BillingError::PeriodBoundary);
        }
        let eligible = duty
            .iter()
            .filter(|(id, _)| {
                let port = service.devices()[id].port;
                self.connected(self.bindings[&port].account)
            })
            .map(|(&id, &d)| (id, d))
            .collect();
        let priorities = self
            .bindings
            .iter()
            .map(|(&p, b)| (p, b.priority))
            .collect();
        let mut next_protection = protection.clone();
        let mut report = service
            .serve_prioritized(&mut next_protection, hours, supply, &eligible, &priorities)
            .map_err(BillingError::Service)?;
        let wh = self
            .ratings
            .keys()
            .map(|&p| (p, report.flow.loads.get(&p).map_or(0, |l| l.delivered_wh)))
            .collect();
        for (&id, device) in service.devices() {
            if !self.connected(self.bindings[&device.port].account) {
                let requested_wh = (device.watts
                    * u64::from(hours)
                    * u64::from(duty.get(&id).copied().unwrap_or(0)))
                .div_ceil(1000);
                report.devices.insert(
                    id,
                    DeviceService {
                        requested_wh,
                        delivered_wh: 0,
                        unmet_wh: requested_wh,
                    },
                );
            }
        }
        self.reading(hours, wh)?;
        *protection = next_protection;
        Ok(report)
    }

    /// Charge once per account per period. Progressive rates are minor currency units per kWh.
    /// Round upward once after summing both tiers, including all bound ports.
    pub fn close(&mut self) -> Result<(), BillingError> {
        self.room()?;
        if self.elapsed != self.tariff.period_hours {
            return Err(BillingError::PeriodBoundary);
        }
        let next_period = self.period.checked_add(1).ok_or(BillingError::Overflow)?;
        let mut totals = BTreeMap::<AccountId, u64>::new();
        for (&port, &wh) in &self.meters {
            let total = totals.entry(self.bindings[&port].account).or_default();
            *total = total.checked_add(wh).ok_or(BillingError::Overflow)?;
        }
        let mut invoices = Vec::new();
        for (account, wh) in totals {
            let low = wh.min(self.tariff.threshold_wh);
            let numerator = u128::from(low) * u128::from(self.tariff.rate)
                + u128::from(wh - low) * u128::from(self.tariff.excess_rate);
            let charge =
                u64::try_from(numerator.div_ceil(1000)).map_err(|_| BillingError::Overflow)?;
            if charge != 0 {
                invoices.push(Invoice {
                    period: self.period,
                    account,
                    wh,
                    charge,
                    unpaid: charge,
                });
            }
        }
        self.invoices.extend(invoices);
        self.period = next_period;
        self.elapsed = 0;
        self.meters.clear();
        self.events.push(Event::Close);
        Ok(())
    }

    /// Transfer real cash to the utility and apply it oldest-first. Repeated IDs are idempotent.
    pub fn pay(
        &mut self,
        id: CommandId,
        account: AccountId,
        amount: u64,
    ) -> Result<(), BillingError> {
        if let Some(&(a, n)) = self.payments.get(&id) {
            return if a == account && n == amount {
                Ok(())
            } else {
                Err(BillingError::InvalidPayment)
            };
        }
        self.room()?;
        if !self.bindings.values().any(|b| b.account == account) {
            return Err(BillingError::UnknownAccount);
        }
        let due: u128 = self
            .invoices
            .iter()
            .filter(|i| i.account == account)
            .map(|i| u128::from(i.unpaid))
            .sum();
        if amount == 0 || u128::from(amount) > due {
            return Err(BillingError::InvalidPayment);
        }
        let outcome = self
            .cash
            .apply(
                self.period,
                Command {
                    id,
                    action: Action::Transfer {
                        from: account,
                        to: self.utility,
                        amount,
                    },
                },
            )
            .map_err(BillingError::Cash)?;
        debug_assert!(matches!(outcome, Outcome::Committed(_)));
        let mut left = amount;
        for invoice in self.invoices.iter_mut().filter(|i| i.account == account) {
            let paid = left.min(invoice.unpaid);
            invoice.unpaid -= paid;
            left -= paid;
        }
        self.payments.insert(id, (account, amount));
        self.events.push(Event::Payment {
            id,
            account,
            amount,
        });
        Ok(())
    }

    fn header(&self) -> String {
        let t = self.tariff;
        let mut out = format!(
            "EL07-1\nT {} {} {} {} {}\nU {}\n",
            t.period_hours, t.threshold_wh, t.rate, t.excess_rate, t.grace_periods, self.utility.0
        );
        for (&id, &cash) in &self.opening {
            out.push_str(&format!("A {} {}\n", id.0, cash));
        }
        for (&port, binding) in &self.bindings {
            out.push_str(&format!(
                "P {} {} {} {}\n",
                port.0, binding.account.0, binding.priority, self.ratings[&port]
            ));
        }
        out
    }

    /// Canonical versioned replay envelope, including the explicit opening configuration.
    pub fn snapshot(&self) -> String {
        let mut out = self.header();
        out.push_str("EVENTS\n");
        for event in &self.events {
            match event {
                Event::Reading { hours, wh } => {
                    out.push_str(&format!("R {hours}"));
                    for (&port, &amount) in wh {
                        out.push_str(&format!(" {}:{amount}", port.0));
                    }
                    out.push('\n');
                }
                Event::Close => out.push_str("C\n"),
                Event::Payment {
                    id,
                    account,
                    amount,
                } => {
                    out.push_str(&format!("Y {} {} {amount}\n", id.0, account.0));
                }
            }
        }
        out
    }

    /// Restore against the same genesis. Reject noncanonical, oversized or invalid replay.
    pub fn restore(mut genesis: Self, snapshot: &str) -> Result<Self, BillingError> {
        if !genesis.events.is_empty() || snapshot.len() > 16_000_000 {
            return Err(BillingError::InvalidSnapshot);
        }
        let prefix = format!("{}EVENTS\n", genesis.header());
        let body = snapshot
            .strip_prefix(&prefix)
            .ok_or(BillingError::InvalidSnapshot)?;
        let invalid = BillingError::InvalidSnapshot;
        for line in body.lines() {
            let mut fields = line.split_whitespace();
            match fields.next() {
                Some("R") => {
                    let hours = fields.next().ok_or(invalid)?.parse().map_err(|_| invalid)?;
                    let mut wh = BTreeMap::new();
                    for field in fields {
                        let (port, amount) = field.split_once(':').ok_or(invalid)?;
                        let port = PortId(port.parse().map_err(|_| invalid)?);
                        let amount = amount.parse().map_err(|_| invalid)?;
                        if wh.insert(port, amount).is_some() {
                            return Err(invalid);
                        }
                    }
                    genesis.reading(hours, wh).map_err(|_| invalid)?;
                }
                Some("C") if fields.next().is_none() => genesis.close().map_err(|_| invalid)?,
                Some("Y") => {
                    let id = CommandId(fields.next().ok_or(invalid)?.parse().map_err(|_| invalid)?);
                    let account =
                        AccountId(fields.next().ok_or(invalid)?.parse().map_err(|_| invalid)?);
                    let amount = fields.next().ok_or(invalid)?.parse().map_err(|_| invalid)?;
                    if fields.next().is_some() {
                        return Err(invalid);
                    }
                    genesis.pay(id, account, amount).map_err(|_| invalid)?;
                }
                _ => return Err(invalid),
            }
        }
        if genesis.snapshot() != snapshot {
            return Err(invalid);
        }
        Ok(genesis)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::electrical::ElectricalTopology;
    use crate::physical::buildings::BuildingRegister;
    use crate::physical::zoning::LandRegister;
    use crate::physical::Topology;

    fn fixture(
        rate: u64,
        grace: u64,
        funds: u64,
    ) -> (ElectricalTopology, BuildingService, Billing) {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let grid = ElectricalTopology::fixture(&sites, &buildings).unwrap();
        let service = BuildingService::fixture(&grid).unwrap();
        let bindings = service
            .ratings()
            .keys()
            .enumerate()
            .map(|(i, &port)| {
                (
                    port,
                    Binding {
                        account: AccountId(i as u64 + 1),
                        priority: (i % 3) as u8,
                    },
                )
            })
            .collect();
        let mut accounts: Vec<_> = (0..service.ratings().len())
            .map(|i| (AccountId(i as u64 + 1), funds))
            .collect();
        accounts.push((AccountId(1000), 0));
        let billing = Billing::new(
            Tariff {
                period_hours: 2,
                threshold_wh: 1000,
                rate,
                excess_rate: rate * 2,
                grace_periods: grace,
            },
            &service,
            bindings,
            AccountId(1000),
            &accounts,
        )
        .unwrap();
        (grid, service, billing)
    }

    fn interval(
        grid: &ElectricalTopology,
        service: &BuildingService,
        billing: &mut Billing,
        watts: u64,
    ) -> ServiceReport {
        let mut protection = ProtectionWorld::new(grid);
        let duty = service.devices().keys().map(|&id| (id, 1000)).collect();
        billing
            .serve(
                service,
                &mut protection,
                1,
                &BTreeMap::from([(BusId(1), watts)]),
                &duty,
            )
            .unwrap()
    }

    #[test]
    fn settlement_and_disconnect() {
        let (grid, service, mut billing) = fixture(10, 1, 100_000);
        let genesis = billing.clone();
        let first = interval(&grid, &service, &mut billing, 60_000);
        assert!(first.flow.balanced());
        assert_eq!(billing.close(), Err(BillingError::PeriodBoundary));
        interval(&grid, &service, &mut billing, 60_000);
        billing.close().unwrap();
        assert!(!billing.connected(AccountId(1)));
        let invoice = billing
            .invoices()
            .iter()
            .find(|i| i.account == AccountId(1))
            .unwrap()
            .clone();
        let before = billing.clone();
        assert_eq!(
            billing.pay(CommandId(1), AccountId(1), invoice.charge + 1),
            Err(BillingError::InvalidPayment)
        );
        assert_eq!(billing, before);
        let disconnected = interval(&grid, &service, &mut billing, 60_000);
        for (&id, device) in service.devices() {
            if billing.bindings[&device.port].account == AccountId(1) {
                assert_eq!(disconnected.devices[&id].delivered_wh, 0);
                assert!(disconnected.devices[&id].unmet_wh > 0);
            }
        }
        billing
            .pay(CommandId(1), AccountId(1), invoice.charge)
            .unwrap();
        assert!(billing.connected(AccountId(1)));
        let paid = billing.clone();
        billing
            .pay(CommandId(1), AccountId(1), invoice.charge)
            .unwrap();
        assert_eq!(billing, paid);
        assert_eq!(billing.cash().cash(AccountId(1000)), Some(invoice.charge));
        assert_eq!(billing.cash().total_cash(), genesis.cash().total_cash());
        assert_eq!(
            Billing::restore(genesis, &billing.snapshot()).unwrap(),
            billing
        );
    }

    #[test]
    fn matched_tariff_evidence() {
        for rate in [1, 10, 100] {
            for watts in [0, 10_000, 30_000, 60_000] {
                for grace in [1, 2] {
                    let (grid, service, mut billing) = fixture(rate, grace, 1_000_000);
                    let genesis = billing.clone();
                    for _ in 0..2 {
                        assert!(interval(&grid, &service, &mut billing, watts)
                            .flow
                            .balanced());
                    }
                    billing.close().unwrap();
                    let charged: u64 = billing.invoices().iter().map(|i| i.charge).sum();
                    let delivered: u64 = billing.invoices().iter().map(|i| i.wh).sum();
                    let disconnected = billing
                        .bindings
                        .values()
                        .filter(|b| !billing.connected(b.account))
                        .count();
                    assert_eq!(billing.cash().total_cash(), genesis.cash().total_cash());
                    assert_eq!(
                        Billing::restore(genesis, &billing.snapshot()).unwrap(),
                        billing
                    );
                    println!("EL07_ROW rate={rate} watts={watts} grace={grace} delivered_wh={delivered} charge={charged} disconnected={disconnected} balanced=true replay_equal=true");
                }
            }
        }
    }
}
