//! WA07: metered water charges with explicit cash settlement and service priorities.
use super::{distribution, maintenance::Maintenance, plumbing, FixtureId, WaterTopology};
use crate::economy::{AccountId, Action, Command, CommandId, Economy};
use std::collections::BTreeMap;

const LIMIT: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub account: AccountId,
    pub priority: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tariff {
    pub period_hours: u8,
    /// Minor currency units per thousand liters.
    pub rate: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invoice {
    pub period: u64,
    pub account: AccountId,
    pub liters: u64,
    pub charge: u64,
    pub unpaid: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Reading {
        hours: u8,
        liters: BTreeMap<FixtureId, u64>,
    },
    Close,
    Pay {
        id: CommandId,
        account: AccountId,
        amount: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Reading,
    Period,
    Payment,
    Cash,
    Overflow,
    Capacity,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Billing {
    topology: WaterTopology,
    tariff: Tariff,
    bindings: BTreeMap<FixtureId, Binding>,
    utility: AccountId,
    opening: BTreeMap<AccountId, u64>,
    cash: Economy,
    period: u64,
    elapsed: u8,
    meters: BTreeMap<FixtureId, u64>,
    invoices: Vec<Invoice>,
    events: Vec<Event>,
    payments: BTreeMap<CommandId, (AccountId, u64)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    genesis: Billing,
    events: Vec<Event>,
}

impl Billing {
    pub fn new(
        topology: &WaterTopology,
        tariff: Tariff,
        bindings: BTreeMap<FixtureId, Binding>,
        utility: AccountId,
        accounts: &[(AccountId, u64)],
    ) -> Result<Self, Error> {
        if !(1..=24).contains(&tariff.period_hours)
            || topology
                .inventory()
                .fixtures
                .iter()
                .map(|f| f.id)
                .ne(bindings.keys().copied())
        {
            return Err(Error::Config);
        }
        let cash = Economy::multi_genesis(accounts, &[]).map_err(|_| Error::Cash)?;
        if cash.cash(utility).is_none()
            || bindings
                .values()
                .any(|b| b.account == utility || cash.cash(b.account).is_none())
        {
            return Err(Error::Config);
        }
        Ok(Self {
            topology: topology.clone(),
            tariff,
            bindings,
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

    /// Apply service priorities and maintenance isolation to the distribution request.
    pub fn allocate(
        &self,
        network: &distribution::Distribution,
        maintenance: &Maintenance,
        request: &distribution::Request,
    ) -> Result<distribution::Flow, Error> {
        if network.topology() != &self.topology || !maintenance.matches(&self.topology) {
            return Err(Error::Config);
        }
        let mut request = request.clone();
        request.isolated.extend(maintenance.isolated());
        let priorities = self
            .bindings
            .iter()
            .map(|(&id, b)| (id, b.priority))
            .collect();
        network
            .allocate_prioritized(&request, &priorities)
            .map_err(|_| Error::Reading)
    }

    fn room(&self) -> Result<(), Error> {
        if self.events.len() >= LIMIT {
            Err(Error::Capacity)
        } else {
            Ok(())
        }
    }

    /// Meter accepted potable intake. Refused intake is excluded.
    pub fn read(&mut self, hours: u8, receipt: &plumbing::Receipt) -> Result<(), Error> {
        let liters = receipt
            .fixtures
            .iter()
            .map(|(&id, a)| (id, a.accepted))
            .collect();
        self.apply(Event::Reading { hours, liters })
    }

    pub fn close(&mut self) -> Result<(), Error> {
        self.apply(Event::Close)
    }

    pub fn pay(&mut self, id: CommandId, account: AccountId, amount: u64) -> Result<(), Error> {
        if let Some(&old) = self.payments.get(&id) {
            return if old == (account, amount) {
                Ok(())
            } else {
                Err(Error::Payment)
            };
        }
        self.apply(Event::Pay {
            id,
            account,
            amount,
        })
    }

    fn apply(&mut self, event: Event) -> Result<(), Error> {
        self.room()?;
        let mut next = self.clone();
        match &event {
            Event::Reading { hours, liters } => {
                if *hours == 0 || *hours > next.tariff.period_hours - next.elapsed {
                    return Err(Error::Period);
                }
                for (&id, &amount) in liters {
                    let fixture = next
                        .topology
                        .inventory()
                        .fixtures
                        .iter()
                        .find(|f| f.id == id)
                        .ok_or(Error::Reading)?;
                    if u128::from(amount) > u128::from(fixture.liters_per_hour) * u128::from(*hours)
                    {
                        return Err(Error::Reading);
                    }
                    let meter = next.meters.entry(id).or_default();
                    *meter = meter.checked_add(amount).ok_or(Error::Overflow)?;
                }
                next.elapsed += hours;
            }
            Event::Close => {
                if next.elapsed != next.tariff.period_hours {
                    return Err(Error::Period);
                }
                let mut totals = BTreeMap::<AccountId, u64>::new();
                for (&id, &amount) in &next.meters {
                    let account = next.bindings.get(&id).ok_or(Error::Reading)?.account;
                    let total = totals.entry(account).or_default();
                    *total = total.checked_add(amount).ok_or(Error::Overflow)?;
                }
                for (account, liters) in totals {
                    let charge = u64::try_from(
                        (u128::from(liters) * u128::from(next.tariff.rate)).div_ceil(1000),
                    )
                    .map_err(|_| Error::Overflow)?;
                    if charge > 0 {
                        next.invoices.push(Invoice {
                            period: next.period,
                            account,
                            liters,
                            charge,
                            unpaid: charge,
                        });
                    }
                }
                next.period = next.period.checked_add(1).ok_or(Error::Overflow)?;
                next.elapsed = 0;
                next.meters.clear();
            }
            Event::Pay {
                id,
                account,
                amount,
            } => {
                if next.payments.contains_key(id)
                    || !next.bindings.values().any(|b| b.account == *account)
                {
                    return Err(Error::Payment);
                }
                let due: u128 = next
                    .invoices
                    .iter()
                    .filter(|i| i.account == *account)
                    .map(|i| u128::from(i.unpaid))
                    .sum();
                if *amount == 0 || u128::from(*amount) > due {
                    return Err(Error::Payment);
                }
                next.cash
                    .apply(
                        next.period,
                        Command {
                            id: *id,
                            action: Action::Transfer {
                                from: *account,
                                to: next.utility,
                                amount: *amount,
                            },
                        },
                    )
                    .map_err(|_| Error::Cash)?;
                let mut left = *amount;
                for invoice in next.invoices.iter_mut().filter(|i| i.account == *account) {
                    let paid = left.min(invoice.unpaid);
                    invoice.unpaid -= paid;
                    left -= paid;
                }
                next.payments.insert(*id, (*account, *amount));
            }
        }
        next.events.push(event);
        *self = next;
        Ok(())
    }

    pub fn snapshot(&self) -> Snapshot {
        let mut genesis = self.clone();
        genesis.cash = Economy::multi_genesis(
            &self
                .opening
                .iter()
                .map(|(&a, &v)| (a, v))
                .collect::<Vec<_>>(),
            &[],
        )
        .expect("validated opening");
        genesis.period = 0;
        genesis.elapsed = 0;
        genesis.meters.clear();
        genesis.invoices.clear();
        genesis.events.clear();
        genesis.payments.clear();
        Snapshot {
            version: 1,
            genesis,
            events: self.events.clone(),
        }
    }

    pub fn restore(snapshot: &Snapshot) -> Result<Self, Error> {
        if snapshot.version != 1 || snapshot.events.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let mut world = snapshot.genesis.clone();
        for event in &snapshot.events {
            world.apply(event.clone()).map_err(|_| Error::Snapshot)?;
        }
        if world.snapshot() != *snapshot {
            return Err(Error::Snapshot);
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::super::plumbing::Account;
    use super::*;
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, Topology};

    #[test]
    fn metering_settlement_and_replay() {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let water = WaterTopology::fixture(&sites, &buildings).unwrap();
        let bindings = water
            .inventory()
            .fixtures
            .iter()
            .map(|f| {
                (
                    f.id,
                    Binding {
                        account: AccountId(1),
                        priority: 0,
                    },
                )
            })
            .collect();
        let mut billing = Billing::new(
            &water,
            Tariff {
                period_hours: 2,
                rate: 10,
            },
            bindings,
            AccountId(2),
            &[(AccountId(1), 100), (AccountId(2), 0)],
        )
        .unwrap();
        let receipt = plumbing::Receipt {
            fixtures: BTreeMap::from([(
                FixtureId(1),
                Account {
                    accepted: 500,
                    refused: 200,
                    ..Account::default()
                },
            )]),
            parts_used: 0,
            hours_used: 0,
            repairs: Vec::new(),
        };
        billing.read(1, &receipt).unwrap();
        assert_eq!(billing.close(), Err(Error::Period));
        billing.read(1, &receipt).unwrap();
        billing.close().unwrap();
        assert_eq!(billing.invoices()[0].charge, 10);
        billing.pay(CommandId(1), AccountId(1), 4).unwrap();
        billing.pay(CommandId(1), AccountId(1), 4).unwrap();
        assert_eq!(billing.invoices()[0].unpaid, 6);
        assert_eq!(billing.cash().cash(AccountId(2)), Some(4));
        assert_eq!(Billing::restore(&billing.snapshot()).unwrap(), billing);
    }
    #[test]
    fn priority_and_faults_control_service() {
        use crate::physical::roads::RoadGraph;
        use crate::water::maintenance::{self, Command as Work, Target};
        use crate::water::{NodeId, PipeId};
        use std::collections::BTreeSet;

        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let roads = RoadGraph::fixture(&sites, &buildings);
        let water = WaterTopology::fixture(&sites, &buildings).unwrap();
        let inv = water.inventory();
        let network = distribution::Distribution::new(
            &water,
            distribution::Settings {
                elevation_mm: inv
                    .nodes
                    .iter()
                    .filter(|n| n.medium == crate::water::Medium::Potable)
                    .map(|n| (n.id, 0))
                    .collect(),
                loss_mm_per_m: inv.pipes.iter().map(|p| (p.id, 0)).collect(),
                leak_permille: inv.pipes.iter().map(|p| (p.id, 0)).collect(),
                minimum_head_mm: 1000,
            },
        )
        .unwrap();
        let bindings = inv
            .fixtures
            .iter()
            .map(|f| {
                (
                    f.id,
                    Binding {
                        account: AccountId(1),
                        priority: if f.id == FixtureId(2) { 0 } else { 1 },
                    },
                )
            })
            .collect();
        let billing = Billing::new(
            &water,
            Tariff {
                period_hours: 1,
                rate: 1,
            },
            bindings,
            AccountId(2),
            &[(AccountId(1), 10), (AccountId(2), 0)],
        )
        .unwrap();
        let mut maintenance = Maintenance::new(
            &water,
            &sites,
            &roads,
            BTreeMap::new(),
            BTreeMap::from([
                (maintenance::Skill::Pipe, 1),
                (maintenance::Skill::Plant, 3),
            ]),
        )
        .unwrap();
        let request = distribution::Request {
            hours: 1,
            sources: BTreeMap::from([(NodeId(3), 1000)]),
            head_mm: BTreeMap::from([(NodeId(3), 20_000)]),
            demand: BTreeMap::from([(FixtureId(1), 1000), (FixtureId(2), 1000)]),
            closed: BTreeSet::new(),
            isolated: BTreeSet::new(),
        };
        let flow = billing.allocate(&network, &maintenance, &request).unwrap();
        assert_eq!(flow.fixtures[&FixtureId(2)].delivered, 1000);
        assert_eq!(flow.fixtures[&FixtureId(1)].delivered, 0);
        maintenance
            .apply(Work::Fault(Target::Pipe(PipeId(12))))
            .unwrap();
        let flow = billing.allocate(&network, &maintenance, &request).unwrap();
        assert_eq!(flow.fixtures[&FixtureId(2)].delivered, 0);
        assert_eq!(flow.fixtures[&FixtureId(1)].delivered, 1000);
        assert!(flow.balanced());
    }
}
