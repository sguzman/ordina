//! E02 competing firms, funded jobs and explicit wage obligations.
use crate::circulation::{BREAD, GOODS, HOUSEHOLDS, INPUT, MAX_DAYS, PRODUCER, REGION};
use crate::economy::{
    AccountId, Action, Command, CommandId, CommodityId, Economy, Reject, MILK, RESIDENT, SHOP,
};

pub const SERVICES: AccountId = AccountId(5);
pub const SERVICE: CommodityId = CommodityId(4);
pub const FIRMS: [AccountId; 2] = [PRODUCER, SERVICES];
const WAGES: [u64; 2] = [16, 14];
const MAGIC: &[u8; 8] = b"ORDE0002";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub regional_cash: u64,
    pub producer_cash: u64,
    pub shop_cash: u64,
    pub service_cash: u64,
    pub household_cash: [u64; 3],
}
impl Default for Config {
    fn default() -> Self {
        Self {
            regional_cash: 20_000,
            producer_cash: 100,
            shop_cash: 100,
            service_cash: 100,
            household_cash: [12; 3],
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Advance(u64),
    InputPrice(u64),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Input,
    OperatingCost,
    Wholesale,
    Export,
    Retail,
    Payroll,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    InputPrice(u64),
    Offer {
        firm: AccountId,
        slots: u64,
        wage: u64,
        available_cash: u64,
        cost_per_slot: u64,
    },
    Transition {
        worker: AccountId,
        from: Option<AccountId>,
        to: Option<AccountId>,
    },
    Vacancies {
        firm: AccountId,
        unfilled: u64,
    },
    Trade {
        purpose: Purpose,
        action: Action,
        result: Result<CommandId, Reject>,
    },
    Import(u64),
    Production {
        firm: AccountId,
        shifts: u64,
        units_per_good: u64,
    },
    Export {
        commodity: CommodityId,
        quantity: u64,
    },
    ExpiredService(u64),
    Consumption {
        household: AccountId,
        commodity: CommodityId,
        result: Result<(), Reject>,
    },
    WageDue {
        firm: AccountId,
        worker: AccountId,
        amount: u64,
    },
    WageSettlement {
        firm: AccountId,
        worker: AccountId,
        amount: u64,
        paid: bool,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub id: u64,
    pub day: u64,
    pub kind: Kind,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub imported: u128,
    pub input_used: u128,
    pub produced: [u128; 3],
    pub consumed: [u128; 3],
    pub unmet: [u128; 3],
    pub exported: [u128; 3],
    pub expired: u128,
    pub shifts: [u64; 2],
    pub jobless_days: u64,
    pub hires: u64,
    pub layoffs: u64,
    pub switches: u64,
    pub vacancies: u64,
    pub wage_due: u128,
    pub wage_paid: u128,
    pub missed_payments: u64,
    pub firm_revenue: [u128; 2],
    pub operating_cost: [u128; 2],
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labor {
    config: Config,
    economy: Economy,
    initial_cash: u128,
    day: u64,
    input_price: u64,
    jobs: [Option<AccountId>; 3],
    arrears: [[u64; 3]; 2],
    stats: Stats,
    events: Vec<Event>,
    inputs: Vec<Input>,
}
impl Labor {
    pub fn new(config: Config) -> Result<Self, Reject> {
        let mut accounts = vec![
            (RESIDENT, 100),
            (SHOP, config.shop_cash),
            (PRODUCER, config.producer_cash),
            (REGION, config.regional_cash),
            (SERVICES, config.service_cash),
        ];
        accounts.extend(HOUSEHOLDS.into_iter().zip(config.household_cash));
        let economy = Economy::multi_genesis(&accounts, &[MILK, BREAD, INPUT, SERVICE])?;
        let initial_cash = economy.total_cash();
        Ok(Self {
            config,
            economy,
            initial_cash,
            day: 0,
            input_price: 1,
            jobs: [None; 3],
            arrears: [[0; 3]; 2],
            stats: Stats::default(),
            events: Vec::new(),
            inputs: Vec::new(),
        })
    }
    pub fn day(&self) -> u64 {
        self.day
    }
    pub fn economy(&self) -> &Economy {
        &self.economy
    }
    pub fn stats(&self) -> Stats {
        self.stats
    }
    pub fn jobs(&self) -> [Option<AccountId>; 3] {
        self.jobs
    }
    pub fn events(&self) -> &[Event] {
        &self.events
    }
    pub fn outstanding_wages(&self) -> u128 {
        self.arrears.iter().flatten().map(|&v| u128::from(v)).sum()
    }
    pub fn balanced(&self) -> bool {
        self.economy.total_cash() == self.initial_cash
            && self.economy.total_stock(INPUT) + self.stats.input_used == self.stats.imported
            && self.stats.input_used == self.stats.produced[0] + self.stats.produced[1]
            && [MILK, BREAD, SERVICE]
                .into_iter()
                .enumerate()
                .all(|(i, c)| {
                    self.economy.total_stock(c)
                        + self.stats.consumed[i]
                        + self.stats.exported[i]
                        + if i == 2 { self.stats.expired } else { 0 }
                        == self.stats.produced[i]
                })
            && self.stats.wage_paid + self.outstanding_wages() == self.stats.wage_due
    }
    fn cash(&self, id: AccountId) -> u64 {
        self.economy.cash(id).unwrap()
    }
    fn stock(&self, id: AccountId, c: CommodityId) -> u64 {
        self.economy.stock(id, c).unwrap()
    }
    fn emit(&mut self, kind: Kind) {
        self.events.push(Event {
            id: self.events.len() as u64 + 1,
            day: self.day,
            kind,
        });
    }
    fn trade(&mut self, purpose: Purpose, action: Action) -> bool {
        let id = CommandId(self.economy.journal().len() as u64 + 1);
        let result = self
            .economy
            .apply(self.day, Command { id, action })
            .map(|_| id);
        self.emit(Kind::Trade {
            purpose,
            action,
            result,
        });
        result.is_ok()
    }
    fn purchase(
        &mut self,
        purpose: Purpose,
        buyer: AccountId,
        seller: AccountId,
        commodity: CommodityId,
        quantity: u64,
        unit_price: u64,
    ) -> bool {
        self.trade(
            purpose,
            Action::Purchase {
                buyer,
                seller,
                commodity,
                quantity,
                unit_price,
            },
        )
    }
    fn settle(&mut self, firm: usize, worker: usize) {
        let amount = self.arrears[firm][worker];
        if amount == 0 {
            return;
        }
        let paid = self.trade(
            Purpose::Payroll,
            Action::Transfer {
                from: FIRMS[firm],
                to: HOUSEHOLDS[worker],
                amount,
            },
        );
        if paid {
            self.arrears[firm][worker] = 0;
            self.stats.wage_paid += u128::from(amount);
        } else {
            self.stats.missed_payments += 1;
        }
        self.emit(Kind::WageSettlement {
            firm: FIRMS[firm],
            worker: HOUSEHOLDS[worker],
            amount,
            paid,
        });
    }
    fn export(
        &mut self,
        firm: usize,
        commodity: CommodityId,
        index: usize,
        limit: u64,
        price: u64,
    ) {
        let quantity = limit
            .min(self.stock(FIRMS[firm], commodity))
            .min(self.cash(REGION) / price);
        if quantity > 0
            && self.purchase(
                Purpose::Export,
                REGION,
                FIRMS[firm],
                commodity,
                quantity,
                price,
            )
        {
            self.economy
                .inventory_flow(REGION, &[(commodity, quantity, 0)])
                .expect("committed export");
            self.stats.exported[index] += u128::from(quantity);
            self.stats.firm_revenue[firm] += u128::from(quantity) * u128::from(price);
            self.emit(Kind::Export {
                commodity,
                quantity,
            });
        }
    }
    fn step(&mut self) {
        self.day += 1;
        // Prior earned wages get first claim on available cash.
        for firm in 0..2 {
            for worker in 0..3 {
                self.settle(firm, worker);
            }
        }
        let imported = 12 - self.stock(REGION, INPUT);
        if imported > 0 {
            self.economy
                .inventory_flow(REGION, &[(INPUT, 0, imported)])
                .expect("bounded import");
            self.stats.imported += u128::from(imported);
            self.emit(Kind::Import(imported));
        }
        // One producer shift uses 6 input units and produces 3 of each good.
        // A service shift costs 2 operating units of cash and produces 6 ephemeral services.
        let costs = [6 * self.input_price + WAGES[0], 2 + WAGES[1]];
        let capacity = [
            2.min(self.stock(REGION, INPUT) / 6)
                .min((12 - self.stock(PRODUCER, MILK)) / 3)
                .min((12 - self.stock(PRODUCER, BREAD)) / 3),
            2,
        ];
        let mut slots = [0u64; 2];
        for (firm, &id) in FIRMS.iter().enumerate() {
            let cash = self.cash(id);
            if self.arrears[firm].iter().all(|&v| v == 0) {
                slots[firm] = capacity[firm].min(cash / costs[firm]);
            }
            self.emit(Kind::Offer {
                firm: id,
                slots: slots[firm],
                wage: WAGES[firm],
                available_cash: cash,
                cost_per_slot: costs[firm],
            });
        }
        // Higher wage first; incumbents retain priority among equally eligible workers.
        let old = self.jobs;
        let mut next = [None; 3];
        let mut filled = [0u64; 2];
        for (firm, &id) in FIRMS.iter().enumerate() {
            for incumbent in [true, false] {
                for worker in 0..3 {
                    if next[worker].is_none()
                        && (old[worker] == Some(id)) == incumbent
                        && filled[firm] < slots[firm]
                    {
                        next[worker] = Some(id);
                        filled[firm] += 1;
                    }
                }
            }
            let unfilled = slots[firm] - filled[firm];
            self.stats.vacancies += unfilled;
            self.emit(Kind::Vacancies { firm: id, unfilled });
        }
        for (worker, &id) in HOUSEHOLDS.iter().enumerate() {
            if old[worker] != next[worker] {
                match (old[worker], next[worker]) {
                    (None, Some(_)) => self.stats.hires += 1,
                    (Some(_), None) => self.stats.layoffs += 1,
                    (Some(_), Some(_)) => self.stats.switches += 1,
                    _ => {}
                }
                self.emit(Kind::Transition {
                    worker: id,
                    from: old[worker],
                    to: next[worker],
                });
            }
            if next[worker].is_none() {
                self.stats.jobless_days += 1;
            }
        }
        self.jobs = next;
        // Commit operating purchases; funded offers normally guarantee funds, but
        // a checked transaction can still fail (e.g. recipient overflow).
        let mut completed = [0u64; 2];
        let raw = filled[0] * 6;
        if raw > 0
            && self.purchase(
                Purpose::Input,
                PRODUCER,
                REGION,
                INPUT,
                raw,
                self.input_price,
            )
        {
            self.stats.operating_cost[0] += u128::from(raw) * u128::from(self.input_price);
            let output = filled[0] * 3;
            self.economy
                .inventory_flow(
                    PRODUCER,
                    &[(INPUT, raw, 0), (MILK, 0, output), (BREAD, 0, output)],
                )
                .expect("reserved recipe");
            self.stats.input_used += u128::from(raw);
            self.stats.produced[0] += u128::from(output);
            self.stats.produced[1] += u128::from(output);
            completed[0] = filled[0];
            self.emit(Kind::Production {
                firm: PRODUCER,
                shifts: filled[0],
                units_per_good: output,
            });
        }
        let service_cost = filled[1] * 2;
        if service_cost > 0
            && self.trade(
                Purpose::OperatingCost,
                Action::Transfer {
                    from: SERVICES,
                    to: REGION,
                    amount: service_cost,
                },
            )
        {
            self.stats.operating_cost[1] += u128::from(service_cost);
            let output = filled[1] * 6;
            self.economy
                .inventory_flow(SERVICES, &[(SERVICE, 0, output)])
                .expect("bounded service");
            self.stats.produced[2] += u128::from(output);
            completed[1] = filled[1];
            self.emit(Kind::Production {
                firm: SERVICES,
                shifts: filled[1],
                units_per_good: output,
            });
        }
        for (i, good) in GOODS.into_iter().enumerate() {
            let quantity = 3u64
                .saturating_sub(self.stock(SHOP, good))
                .min(self.stock(PRODUCER, good))
                .min(self.cash(SHOP) / 5);
            if quantity > 0 && self.purchase(Purpose::Wholesale, SHOP, PRODUCER, good, quantity, 5)
            {
                self.stats.firm_revenue[0] += u128::from(quantity) * 5;
            }
            self.export(0, good, i, 3, 4);
        }
        // Work earns a liability even if settlement fails. No double payment.
        for (firm, &id) in FIRMS.iter().enumerate() {
            if completed[firm] > 0 {
                self.stats.shifts[firm] += completed[firm];
                for (worker, &household) in HOUSEHOLDS.iter().enumerate() {
                    if self.jobs[worker] == Some(id) {
                        self.arrears[firm][worker] += WAGES[firm];
                        self.stats.wage_due += u128::from(WAGES[firm]);
                        self.emit(Kind::WageDue {
                            firm: id,
                            worker: household,
                            amount: WAGES[firm],
                        });
                        self.settle(firm, worker);
                    }
                }
            }
        }
        for household in HOUSEHOLDS {
            for (i, good) in [MILK, BREAD, SERVICE].into_iter().enumerate() {
                let (seller, price) = if i == 2 { (SERVICES, 2) } else { (SHOP, 6) };
                if self.stock(household, good) == 0
                    && self.purchase(Purpose::Retail, household, seller, good, 1, price)
                    && i == 2
                {
                    self.stats.firm_revenue[1] += u128::from(price);
                }
                let result = self.economy.inventory_flow(household, &[(good, 1, 0)]);
                self.emit(Kind::Consumption {
                    household,
                    commodity: good,
                    result,
                });
                if result.is_ok() {
                    self.stats.consumed[i] += 1;
                } else {
                    self.stats.unmet[i] += 1;
                }
            }
        }
        self.export(1, SERVICE, 2, 6, 5);
        let expired = self.stock(SERVICES, SERVICE);
        if expired > 0 {
            self.economy
                .inventory_flow(SERVICES, &[(SERVICE, expired, 0)])
                .expect("service expiry");
            self.stats.expired += u128::from(expired);
            self.emit(Kind::ExpiredService(expired));
        }
        assert!(self.balanced(), "labor stock-flow invariant");
        self.inputs.push(Input::Advance(1));
    }
    pub fn apply(&mut self, input: Input) -> Result<(), Reject> {
        match input {
            Input::Advance(days) => {
                if self.day.checked_add(days).is_none_or(|end| end > MAX_DAYS) {
                    return Err(Reject::Overflow);
                }
                for _ in 0..days {
                    self.step();
                }
                return Ok(());
            }
            Input::InputPrice(price) => {
                if !(1..=1000).contains(&price) {
                    return Err(Reject::InvalidSnapshot);
                }
                self.input_price = price;
                self.emit(Kind::InputPrice(price));
            }
        }
        self.inputs.push(input);
        Ok(())
    }
    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for v in [
            self.config.regional_cash,
            self.config.producer_cash,
            self.config.shop_cash,
            self.config.service_cash,
            self.config.household_cash[0],
            self.config.household_cash[1],
            self.config.household_cash[2],
            self.inputs.len() as u64,
        ] {
            bytes.extend(v.to_le_bytes());
        }
        for &input in &self.inputs {
            let (tag, value) = match input {
                Input::Advance(v) => (0u64, v),
                Input::InputPrice(v) => (1, v),
            };
            bytes.extend(tag.to_le_bytes());
            bytes.extend(value.to_le_bytes());
        }
        bytes
    }
    pub fn restore(bytes: &[u8]) -> Result<Self, Reject> {
        if bytes.len() < 72 || &bytes[..8] != MAGIC {
            return Err(Reject::InvalidSnapshot);
        }
        let mut header = [0u64; 8];
        for (dst, src) in header.iter_mut().zip(bytes[8..72].as_chunks::<8>().0) {
            *dst = u64::from_le_bytes(*src);
        }
        let [regional_cash, producer_cash, shop_cash, service_cash, a, b, c, count] = header;
        let (records, rest) = bytes[72..].as_chunks::<16>();
        if !rest.is_empty() || records.len() as u64 != count {
            return Err(Reject::InvalidSnapshot);
        }
        let mut w = Self::new(Config {
            regional_cash,
            producer_cash,
            shop_cash,
            service_cash,
            household_cash: [a, b, c],
        })?;
        for record in records {
            let [tag, value] = record.as_chunks::<8>().0 else {
                return Err(Reject::InvalidSnapshot);
            };
            let input = match (u64::from_le_bytes(*tag), u64::from_le_bytes(*value)) {
                (0, 1) => Input::Advance(1),
                (1, v) => Input::InputPrice(v),
                _ => return Err(Reject::InvalidSnapshot),
            };
            w.apply(input).map_err(|_| Reject::InvalidSnapshot)?;
        }
        Ok(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn baseline_competing_offers_and_paid_work() {
        let mut w = Labor::new(Config::default()).unwrap();
        w.apply(Input::Advance(90)).unwrap();
        assert_eq!(w.jobs(), [Some(PRODUCER), Some(PRODUCER), Some(SERVICES)]);
        assert_eq!(w.stats().shifts, [180, 90]);
        assert_eq!(w.stats().consumed, [270, 270, 270]);
        assert_eq!(w.stats().jobless_days, 0);
        assert_eq!(w.stats().vacancies, 90);
        assert_eq!(w.outstanding_wages(), 0);
        assert!(w.balanced());
        assert_eq!(Labor::restore(&w.snapshot()).unwrap(), w);
    }
    #[test]
    fn cost_shock_funded_slots_and_worker_switches() {
        let mut normal = Labor::new(Config::default()).unwrap();
        normal.apply(Input::Advance(90)).unwrap();
        let mut shock = Labor::new(Config::default()).unwrap();
        shock.apply(Input::Advance(30)).unwrap();
        shock.apply(Input::InputPrice(8)).unwrap();
        shock.apply(Input::Advance(30)).unwrap();
        assert!(shock.stats().jobless_days > 0);
        assert!(shock.stats().switches > 0);
        assert!(shock.stats().layoffs > 0);
        assert!(shock.events().iter().any(|e|matches!(e.kind,Kind::Offer{firm:PRODUCER,slots:0,available_cash,cost_per_slot,..} if available_cash<cost_per_slot)));
        let mut resumed = Labor::restore(&shock.snapshot()).unwrap();
        for w in [&mut shock, &mut resumed] {
            w.apply(Input::InputPrice(1)).unwrap();
            w.apply(Input::Advance(30)).unwrap();
        }
        assert_eq!(shock, resumed);
        assert!(shock.stats().shifts[0] < normal.stats().shifts[0]);
        assert!(shock.stats().shifts[1] > normal.stats().shifts[1]);
        assert!(shock.balanced());
    }
    #[test]
    fn earned_unpaid_wage_is_preserved_then_retried() {
        let mut w = Labor::new(Config {
            household_cash: [u64::MAX, 12, 12],
            ..Config::default()
        })
        .unwrap();
        w.apply(Input::Advance(1)).unwrap();
        assert_eq!(w.outstanding_wages(), 16);
        assert_eq!(w.stats().missed_payments, 1);
        assert!(w.balanced());
        w.apply(Input::Advance(2)).unwrap();
        assert_eq!(w.outstanding_wages(), 30);
        assert!(w.stats().missed_payments > 1);
        assert!(w.balanced());
        assert_eq!(Labor::restore(&w.snapshot()).unwrap(), w);

        // A slightly smaller opening balance leaves sufficient headroom after
        // day-one spending to settle the original wage on day two.
        let mut retry = Labor::new(Config {
            household_cash: [u64::MAX - 8, 12, 12],
            ..Config::default()
        })
        .unwrap();
        retry.apply(Input::Advance(1)).unwrap();
        assert_eq!(retry.outstanding_wages(), 16);
        retry.apply(Input::Advance(1)).unwrap();
        let settlements=retry.events().iter().filter(|e|e.day==2 && matches!(e.kind,Kind::WageSettlement{firm:PRODUCER,worker,amount:16,paid:true} if worker==HOUSEHOLDS[0])).count();
        assert_eq!(settlements, 1);
        assert!(retry.balanced());
        assert_eq!(Labor::restore(&retry.snapshot()).unwrap(), retry);
    }
    #[test]
    fn zero_firm_funds_and_invalid_controls() {
        let mut w = Labor::new(Config {
            producer_cash: 0,
            service_cash: 0,
            ..Config::default()
        })
        .unwrap();
        let before = w.clone();
        assert!(w.apply(Input::InputPrice(0)).is_err());
        assert!(w.apply(Input::Advance(MAX_DAYS + 1)).is_err());
        assert_eq!(w, before);
        w.apply(Input::Advance(2)).unwrap();
        assert_eq!(w.stats().shifts, [0, 0]);
        assert_eq!(w.stats().jobless_days, 6);
        assert_eq!(w.stats().wage_due, 0);
        assert!(w.balanced());
        let bytes = w.snapshot();
        assert!(Labor::restore(&bytes[..bytes.len() - 1]).is_err());
    }
}
