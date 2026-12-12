//! E03 versioned household economy. E02 remains an independent regression fixture.
use crate::circulation::{BREAD, GOODS, HOUSEHOLDS, INPUT, MAX_DAYS, PRODUCER, REGION};
use crate::economy::{
    AccountId, Action, Command, CommandId, CommodityId, Economy, Reject, MILK, RESIDENT, SHOP,
};

pub const SERVICES: AccountId = AccountId(5);
pub const SERVICE: CommodityId = CommodityId(4);
pub const LANDLORD: AccountId = AccountId(6);
pub const UTILITY: AccountId = AccountId(7);
const BILLERS: [AccountId; 2] = [LANDLORD, UTILITY];
const CHARGES: [[u64; 2]; 3] = [[7, 3], [14, 4], [21, 5]];
const RESERVES: [u64; 3] = [0, 5, 20];
const FOOD_ORDER: [[usize; 2]; 3] = [[0, 1], [1, 0], [0, 1]];
pub const FOOD_PRICES: [u64; 2] = [6, 5];
pub const FIRMS: [AccountId; 2] = [PRODUCER, SERVICES];
const WAGES: [u64; 2] = [16, 14];
const MAGIC: &[u8; 8] = b"ORDE0003";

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
            household_cash: [8, 40, 100],
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Advance(u64),
    InputPrice(u64),
    PlayerOrder {
        commodity: CommodityId,
        quantity: u64,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Input,
    OperatingCost,
    Wholesale,
    Export,
    Retail,
    Payroll,
    Bill,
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
    BillDue {
        household: AccountId,
        biller: AccountId,
        amount: u64,
    },
    BillSettlement {
        household: AccountId,
        biller: AccountId,
        amount: u64,
        paid: bool,
    },
    Substitution {
        household: AccountId,
        preferred: CommodityId,
        actual: CommodityId,
    },
    PlayerOrder {
        commodity: CommodityId,
        quantity: u64,
    },
    PlayerPurchase {
        commodity: CommodityId,
        quantity: u64,
        paid: bool,
    },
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
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HouseholdStats {
    pub income: u128,
    pub food_spending: u128,
    pub service_spending: u128,
    pub food_servings: u64,
    pub unmet_food: u64,
    pub substitutions: u64,
    pub service_units: u64,
    pub bills_due: [u128; 2],
    pub bills_paid: [u128; 2],
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HouseholdEconomy {
    config: Config,
    economy: Economy,
    initial_cash: u128,
    day: u64,
    input_price: u64,
    jobs: [Option<AccountId>; 3],
    arrears: [[u64; 3]; 2],
    bills: [[u64; 2]; 3],
    household_stats: [HouseholdStats; 3],
    player_order: Option<(CommodityId, u64)>,
    stats: Stats,
    events: Vec<Event>,
    inputs: Vec<Input>,
}
impl HouseholdEconomy {
    pub fn new(config: Config) -> Result<Self, Reject> {
        let mut accounts = vec![
            (RESIDENT, 100),
            (SHOP, config.shop_cash),
            (PRODUCER, config.producer_cash),
            (REGION, config.regional_cash),
            (SERVICES, config.service_cash),
            (LANDLORD, 0),
            (UTILITY, 0),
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
            bills: [[0; 2]; 3],
            household_stats: [HouseholdStats::default(); 3],
            player_order: None,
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
    pub fn household_stats(&self) -> [HouseholdStats; 3] {
        self.household_stats
    }
    pub fn bills(&self) -> [[u64; 2]; 3] {
        self.bills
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
            && self.household_stats.iter().map(|s| s.income).sum::<u128>() == self.stats.wage_paid
            && self.household_stats.iter().enumerate().all(|(i, s)| {
                (0..2).all(|b| s.bills_due[b] == s.bills_paid[b] + u128::from(self.bills[i][b]))
                    && u128::from(self.config.household_cash[i]) + s.income
                        == u128::from(self.cash(HOUSEHOLDS[i]))
                            + s.food_spending
                            + s.service_spending
                            + s.bills_paid.iter().sum::<u128>()
                    && s.food_servings + s.unmet_food == self.day * 2
            })
            && BILLERS.iter().enumerate().all(|(b, &id)| {
                u128::from(self.cash(id))
                    == self
                        .household_stats
                        .iter()
                        .map(|s| s.bills_paid[b])
                        .sum::<u128>()
            })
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
            self.household_stats[worker].income += u128::from(amount);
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
        // Player request is attempted once before autonomous shoppers, at the same posted prices.
        if let Some((good, quantity)) = self.player_order.take() {
            let price = FOOD_PRICES[usize::from(good == BREAD)];
            let paid = self.purchase(Purpose::Retail, RESIDENT, SHOP, good, quantity, price);
            self.emit(Kind::PlayerPurchase {
                commodity: good,
                quantity,
                paid,
            });
        }
        for (worker, &household) in HOUSEHOLDS.iter().enumerate() {
            // Food is prioritized, with a same-food-basket fallback for each desired serving.
            for preferred in FOOD_ORDER[worker] {
                let mut chosen = None;
                for index in [preferred, 1 - preferred] {
                    let good = GOODS[index];
                    let price = FOOD_PRICES[index];
                    if self.purchase(Purpose::Retail, household, SHOP, good, 1, price) {
                        self.household_stats[worker].food_spending += u128::from(price);
                        let result = self.economy.inventory_flow(household, &[(good, 1, 0)]);
                        self.emit(Kind::Consumption {
                            household,
                            commodity: good,
                            result,
                        });
                        result.expect("just purchased food");
                        self.stats.consumed[index] += 1;
                        self.household_stats[worker].food_servings += 1;
                        chosen = Some(index);
                        break;
                    }
                }
                if let Some(actual) = chosen {
                    if actual != preferred {
                        self.household_stats[worker].substitutions += 1;
                        self.emit(Kind::Substitution {
                            household,
                            preferred: GOODS[preferred],
                            actual: GOODS[actual],
                        });
                    }
                } else {
                    self.stats.unmet[preferred] += 1;
                    self.household_stats[worker].unmet_food += 1;
                }
            }
            // Weekly rent/utilities accrue once; partial payments use available cash,
            // rent first. No interest, eviction or automatic writeoff in E03.
            for (b, &biller) in BILLERS.iter().enumerate() {
                if self.day.is_multiple_of(7) {
                    let amount = CHARGES[worker][b];
                    self.bills[worker][b] += amount;
                    self.household_stats[worker].bills_due[b] += u128::from(amount);
                    self.emit(Kind::BillDue {
                        household,
                        biller,
                        amount,
                    });
                }
                let amount = self.bills[worker][b].min(self.cash(household));
                if amount > 0 {
                    let paid = self.trade(
                        Purpose::Bill,
                        Action::Transfer {
                            from: household,
                            to: biller,
                            amount,
                        },
                    );
                    if paid {
                        self.bills[worker][b] -= amount;
                        self.household_stats[worker].bills_paid[b] += u128::from(amount);
                    }
                    self.emit(Kind::BillSettlement {
                        household,
                        biller,
                        amount,
                        paid,
                    });
                }
            }
            // Savings target applies to discretionary services only.
            if self.cash(household).saturating_sub(RESERVES[worker]) >= 2
                && self.bills[worker] == [0, 0]
                && self.purchase(Purpose::Retail, household, SERVICES, SERVICE, 1, 2)
            {
                self.household_stats[worker].service_spending += 2;
                self.stats.firm_revenue[1] += 2;
                let result = self.economy.inventory_flow(household, &[(SERVICE, 1, 0)]);
                self.emit(Kind::Consumption {
                    household,
                    commodity: SERVICE,
                    result,
                });
                result.expect("just purchased service");
                self.stats.consumed[2] += 1;
                self.household_stats[worker].service_units += 1;
            } else {
                self.stats.unmet[2] += 1;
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
            Input::PlayerOrder {
                commodity,
                quantity,
            } => {
                if !GOODS.contains(&commodity)
                    || !(1..=3).contains(&quantity)
                    || self.player_order.is_some()
                {
                    return Err(Reject::InvalidSnapshot);
                }
                self.player_order = Some((commodity, quantity));
                self.emit(Kind::PlayerOrder {
                    commodity,
                    quantity,
                });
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
            let (tag, value, extra) = match input {
                Input::Advance(v) => (0u64, v, 0),
                Input::InputPrice(v) => (1, v, 0),
                Input::PlayerOrder {
                    commodity,
                    quantity,
                } => (2, commodity.0, quantity),
            };
            bytes.extend(tag.to_le_bytes());
            bytes.extend(value.to_le_bytes());
            bytes.extend(extra.to_le_bytes());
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
        let (records, rest) = bytes[72..].as_chunks::<24>();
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
            let [tag, value, extra] = record.as_chunks::<8>().0 else {
                return Err(Reject::InvalidSnapshot);
            };
            let input = match (
                u64::from_le_bytes(*tag),
                u64::from_le_bytes(*value),
                u64::from_le_bytes(*extra),
            ) {
                (0, 1, 0) => Input::Advance(1),
                (1, v, 0) => Input::InputPrice(v),
                (2, c, q) => Input::PlayerOrder {
                    commodity: CommodityId(c),
                    quantity: q,
                },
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
    fn heterogeneous_budgets_and_reconciliation() {
        let mut w = HouseholdEconomy::new(Config::default()).unwrap();
        w.apply(Input::Advance(90)).unwrap();
        assert!(w.balanced());
        let s = w.household_stats();
        assert_eq!(s[0].bills_due, [84, 36]);
        assert_eq!(s[1].bills_due, [168, 48]);
        assert_eq!(s[2].bills_due, [252, 60]);
        assert!(s[0].income > s[2].income);
        assert_ne!(s[0].service_units, s[2].service_units);
        assert!(s.iter().map(|v| v.food_servings).sum::<u64>() > 400);
        assert_eq!(HouseholdEconomy::restore(&w.snapshot()).unwrap(), w);
    }
    #[test]
    fn cost_shock_heterogeneous_and_persistent_arrears() {
        let mut normal = HouseholdEconomy::new(Config::default()).unwrap();
        normal.apply(Input::Advance(90)).unwrap();
        let mut shock = HouseholdEconomy::new(Config::default()).unwrap();
        shock.apply(Input::Advance(30)).unwrap();
        shock.apply(Input::InputPrice(8)).unwrap();
        shock.apply(Input::Advance(30)).unwrap();
        assert!(shock.stats().jobless_days > 0);
        let s = shock.household_stats();
        assert!(s.iter().any(|v| v.unmet_food > 0));
        assert!(s.iter().any(|v| v.income != s[0].income));
        assert!(shock.bills().iter().flatten().any(|&v| v > 0));
        let mut restored = HouseholdEconomy::restore(&shock.snapshot()).unwrap();
        for w in [&mut shock, &mut restored] {
            w.apply(Input::InputPrice(1)).unwrap();
            w.apply(Input::Advance(30)).unwrap();
            assert!(w.balanced());
        }
        assert_eq!(shock, restored);
        assert!(shock.stats().wage_paid < normal.stats().wage_paid);
    }
    #[test]
    fn player_purchase_competes_and_replay_preserves_pending_request() {
        let mut active = HouseholdEconomy::new(Config::default()).unwrap();
        let mut idle = active.clone();
        active
            .apply(Input::PlayerOrder {
                commodity: MILK,
                quantity: 3,
            })
            .unwrap();
        let pending = active.clone();
        assert!(active
            .apply(Input::PlayerOrder {
                commodity: BREAD,
                quantity: 1
            })
            .is_err());
        assert_eq!(active, pending);
        active = HouseholdEconomy::restore(&active.snapshot()).unwrap();
        active.apply(Input::Advance(1)).unwrap();
        idle.apply(Input::Advance(1)).unwrap();
        assert_eq!(active.economy().cash(RESIDENT), Some(82));
        assert_eq!(active.economy().stock(RESIDENT, MILK), Some(3));
        assert!(active.household_stats().iter().any(|s| s.substitutions > 0));
        assert!(
            active
                .household_stats()
                .iter()
                .map(|s| s.food_servings)
                .sum::<u64>()
                < idle
                    .household_stats()
                    .iter()
                    .map(|s| s.food_servings)
                    .sum::<u64>()
        );
        assert!(active.balanced());
        assert_eq!(
            HouseholdEconomy::restore(&active.snapshot()).unwrap(),
            active
        );
    }
    #[test]
    fn unpaid_bills_accumulate_without_cash_creation() {
        let mut w = HouseholdEconomy::new(Config {
            producer_cash: 0,
            service_cash: 0,
            household_cash: [0; 3],
            ..Config::default()
        })
        .unwrap();
        let before = w.clone();
        assert!(w
            .apply(Input::PlayerOrder {
                commodity: SERVICE,
                quantity: 1
            })
            .is_err());
        assert!(w.apply(Input::InputPrice(0)).is_err());
        assert_eq!(w, before);
        w.apply(Input::PlayerOrder {
            commodity: MILK,
            quantity: 1,
        })
        .unwrap();
        w.apply(Input::Advance(14)).unwrap();
        assert_eq!(w.bills(), [[14, 6], [28, 8], [42, 10]]);
        assert_eq!(w.economy().cash(LANDLORD), Some(0));
        assert_eq!(w.economy().cash(RESIDENT), Some(100));
        assert!(w.balanced());
        assert_eq!(HouseholdEconomy::restore(&w.snapshot()).unwrap(), w);
        let bytes = w.snapshot();
        assert!(HouseholdEconomy::restore(&bytes[..bytes.len() - 1]).is_err());
    }
}
