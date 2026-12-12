//! E04 bounded working-capital credit and adaptive retail, preserving E03.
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
pub const LENDER: AccountId = AccountId(8);
const MAX_LOAN: u64 = 240;
const BASE_PRICES: [u64; 2] = [6, 5];
pub const FIRMS: [AccountId; 2] = [PRODUCER, SERVICES];
const WAGES: [u64; 2] = [16, 14];
const MAGIC: &[u8; 8] = b"ORDE0004";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub regional_cash: u64,
    pub producer_cash: u64,
    pub shop_cash: u64,
    pub service_cash: u64,
    pub household_cash: [u64; 3],
    pub lender_cash: u64,
    pub credit_limit: u64,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            regional_cash: 20_000,
            producer_cash: 100,
            shop_cash: 100,
            service_cash: 100,
            household_cash: [8, 40, 100],
            lender_cash: 300,
            credit_limit: MAX_LOAN,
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
    LoanDraw,
    LoanRepayment,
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
    CreditDecision {
        requested: u64,
        approved: bool,
    },
    LoanOpened {
        principal: u64,
        interest: u64,
        due_day: u64,
    },
    Installment {
        principal: u64,
        interest: u64,
        paid: bool,
    },
    Default {
        principal: u64,
        interest: u64,
    },
    RetailQuote {
        commodity: CommodityId,
        price: u64,
        target: u64,
        available: u64,
        wholesale: u64,
    },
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
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Loan {
    pub principal: u64,
    pub interest: u64,
    pub next_due: u64,
    pub missed_consecutive: u64,
    pub defaulted: bool,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CreditStats {
    pub originated: u64,
    pub principal_paid: u64,
    pub interest_accrued: u64,
    pub interest_paid: u64,
    pub missed: u64,
    pub defaults: u64,
    pub denied: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditEconomy {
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
    loan: Loan,
    credit: CreditStats,
    prices: [u64; 2],
    targets: [u64; 2],
    sales: [u64; 2],
    shortages: [bool; 2],
    events: Vec<Event>,
    inputs: Vec<Input>,
}
impl CreditEconomy {
    pub fn new(config: Config) -> Result<Self, Reject> {
        if config.credit_limit > MAX_LOAN {
            return Err(Reject::InvalidSnapshot);
        }
        let mut accounts = vec![
            (RESIDENT, 100),
            (SHOP, config.shop_cash),
            (PRODUCER, config.producer_cash),
            (REGION, config.regional_cash),
            (SERVICES, config.service_cash),
            (LANDLORD, 0),
            (UTILITY, 0),
            (LENDER, config.lender_cash),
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
            loan: Loan::default(),
            credit: CreditStats::default(),
            prices: BASE_PRICES,
            targets: [3; 2],
            sales: [3; 2],
            shortages: [false; 2],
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
    pub fn loan(&self) -> Loan {
        self.loan
    }
    pub fn credit_stats(&self) -> CreditStats {
        self.credit
    }
    pub fn prices(&self) -> [u64; 2] {
        self.prices
    }
    pub fn targets(&self) -> [u64; 2] {
        self.targets
    }
    /// Cash minus contractual credit debt and unpaid wages, excluding inventory valuation.
    pub fn producer_net_financial_position(&self) -> i128 {
        i128::from(self.cash(PRODUCER))
            - i128::from(self.loan.principal)
            - i128::from(self.loan.interest)
            - self.arrears[0].iter().map(|&v| i128::from(v)).sum::<i128>()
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
            && self.credit.originated == self.credit.principal_paid + self.loan.principal
            && self.credit.interest_accrued == self.credit.interest_paid + self.loan.interest
            && u128::from(self.config.lender_cash)
                + u128::from(self.credit.principal_paid)
                + u128::from(self.credit.interest_paid)
                == u128::from(self.cash(LENDER)) + u128::from(self.credit.originated)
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
    fn service_loan(&mut self) {
        if self.loan.principal == 0 || self.day < self.loan.next_due {
            return;
        }
        let principal = self.loan.principal.min(40);
        let interest = self.loan.interest;
        let paid = self.trade(
            Purpose::LoanRepayment,
            Action::Transfer {
                from: PRODUCER,
                to: LENDER,
                amount: principal + interest,
            },
        );
        if paid {
            self.loan.principal -= principal;
            self.loan.interest -= interest;
            self.credit.principal_paid += principal;
            self.credit.interest_paid += interest;
            self.loan.missed_consecutive = 0;
        } else {
            self.credit.missed += 1;
            self.loan.missed_consecutive += 1;
            if self.loan.missed_consecutive >= 2 && !self.loan.defaulted {
                self.loan.defaulted = true;
                self.credit.defaults += 1;
                self.emit(Kind::Default {
                    principal: self.loan.principal,
                    interest: self.loan.interest,
                });
            }
        }
        self.loan.next_due = if self.loan.principal == 0 {
            0
        } else {
            self.day + 7
        };
        self.emit(Kind::Installment {
            principal,
            interest,
            paid,
        });
    }
    fn consider_credit(&mut self, required: u64) {
        if required == 0
            || self.cash(PRODUCER) >= required
            || self.credit.originated != 0
            || self.arrears[0].iter().any(|&v| v != 0)
        {
            return;
        }
        let requested = MAX_LOAN;
        let approved = self.config.credit_limit >= requested
            && self.cash(LENDER) >= requested
            && self.trade(
                Purpose::LoanDraw,
                Action::Transfer {
                    from: LENDER,
                    to: PRODUCER,
                    amount: requested,
                },
            );
        self.emit(Kind::CreditDecision {
            requested,
            approved,
        });
        if !approved {
            self.credit.denied += 1;
            return;
        }
        let interest = requested.div_ceil(10);
        self.loan = Loan {
            principal: requested,
            interest,
            next_due: self.day + 7,
            missed_consecutive: 0,
            defaulted: false,
        };
        self.credit.originated = requested;
        self.credit.interest_accrued = interest;
        self.emit(Kind::LoanOpened {
            principal: requested,
            interest,
            due_day: self.loan.next_due,
        });
    }
    fn retail_food(&mut self, buyer: AccountId, index: usize, quantity: u64) -> bool {
        let good = GOODS[index];
        if self.stock(SHOP, good) < quantity && self.cash(buyer) >= quantity * self.prices[index] {
            self.shortages[index] = true;
        }
        let paid = self.purchase(
            Purpose::Retail,
            buyer,
            SHOP,
            good,
            quantity,
            self.prices[index],
        );
        if paid {
            self.sales[index] += quantity;
        }
        paid
    }
    fn step(&mut self) {
        self.day += 1;
        // Prior earned wages get first claim on available cash.
        for firm in 0..2 {
            for worker in 0..3 {
                self.settle(firm, worker);
            }
        }
        self.service_loan();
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
        self.consider_credit(capacity[0] * costs[0]);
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
        let wholesale = 5 + ((self.input_price - 1) / 3).min(2);
        for (i, good) in GOODS.into_iter().enumerate() {
            let prior_shortage = self.shortages[i];
            self.targets[i] = (self.sales[i] + u64::from(prior_shortage)).clamp(3, 6);
            let quantity = self.targets[i]
                .saturating_sub(self.stock(SHOP, good))
                .min(self.stock(PRODUCER, good))
                .min(self.cash(SHOP) / wholesale);
            if quantity > 0
                && self.purchase(
                    Purpose::Wholesale,
                    SHOP,
                    PRODUCER,
                    good,
                    quantity,
                    wholesale,
                )
            {
                self.stats.firm_revenue[0] += u128::from(quantity) * u128::from(wholesale);
            }
            self.export(0, good, i, 3, 4);
            let available = self.stock(SHOP, good);
            self.prices[i] = BASE_PRICES[i]
                + (wholesale - 5)
                + u64::from(prior_shortage)
                + u64::from(available < self.targets[i]);
            self.emit(Kind::RetailQuote {
                commodity: good,
                price: self.prices[i],
                target: self.targets[i],
                available,
                wholesale,
            });
            self.sales[i] = 0;
            self.shortages[i] = false;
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
            let paid = self.retail_food(RESIDENT, usize::from(good == BREAD), quantity);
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
                    let price = self.prices[index];
                    if self.retail_food(household, index, 1) {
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
            self.config.lender_cash,
            self.config.credit_limit,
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
        if bytes.len() < 88 || &bytes[..8] != MAGIC {
            return Err(Reject::InvalidSnapshot);
        }
        let mut header = [0u64; 10];
        for (dst, src) in header.iter_mut().zip(bytes[8..88].as_chunks::<8>().0) {
            *dst = u64::from_le_bytes(*src);
        }
        let [regional_cash, producer_cash, shop_cash, service_cash, a, b, c, lender_cash, credit_limit, count] =
            header;
        let (records, rest) = bytes[88..].as_chunks::<24>();
        if !rest.is_empty() || records.len() as u64 != count {
            return Err(Reject::InvalidSnapshot);
        }
        let mut w = Self::new(Config {
            regional_cash,
            producer_cash,
            shop_cash,
            service_cash,
            household_cash: [a, b, c],
            lender_cash,
            credit_limit,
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
    fn baseline_and_shared_price_player() {
        let mut w = CreditEconomy::new(Config::default()).unwrap();
        w.apply(Input::PlayerOrder {
            commodity: MILK,
            quantity: 3,
        })
        .unwrap();
        w.apply(Input::Advance(1)).unwrap();
        assert_eq!(w.economy().cash(RESIDENT), Some(82));
        assert_eq!(w.economy().stock(RESIDENT, MILK), Some(3));
        assert!(w.household_stats().iter().any(|s| s.unmet_food > 0));
        w.apply(Input::Advance(1)).unwrap();
        assert!(w.prices().iter().any(|&p| p > 6));
        w.apply(Input::Advance(88)).unwrap();
        assert!(w.balanced());
        assert_eq!(CreditEconomy::restore(&w.snapshot()).unwrap(), w);
    }
    #[test]
    fn matched_credit_relief_and_replay() {
        let mut enabled = CreditEconomy::new(Config::default()).unwrap();
        let mut disabled = CreditEconomy::new(Config {
            credit_limit: 0,
            ..Config::default()
        })
        .unwrap();
        for w in [&mut enabled, &mut disabled] {
            w.apply(Input::Advance(30)).unwrap();
            w.apply(Input::InputPrice(8)).unwrap();
            w.apply(Input::Advance(30)).unwrap();
            assert!(w.balanced());
        }
        assert_eq!(enabled.credit_stats().originated, 240);
        assert_eq!(disabled.credit_stats().originated, 0);
        assert!(disabled.credit_stats().denied > 0);
        assert!(enabled.stats().shifts[0] > disabled.stats().shifts[0]);
        let mut resumed = CreditEconomy::restore(&enabled.snapshot()).unwrap();
        for w in [&mut enabled, &mut resumed, &mut disabled] {
            w.apply(Input::InputPrice(1)).unwrap();
            w.apply(Input::Advance(30)).unwrap();
            assert!(w.balanced());
        }
        assert_eq!(enabled, resumed);
    }
    #[test]
    fn contract_default_retains_claim_and_repayment_is_not_revenue() {
        // Direct contract-unit fixture: no other cash movement.
        let mut w = CreditEconomy::new(Config {
            producer_cash: 0,
            ..Config::default()
        })
        .unwrap();
        w.consider_credit(128);
        assert_eq!(w.loan.principal, 240);
        assert_eq!(w.loan.interest, 24);
        assert_eq!(w.producer_net_financial_position(), -24);
        assert_eq!(w.cash(LENDER), 60);
        assert!(w.trade(
            Purpose::OperatingCost,
            Action::Transfer {
                from: PRODUCER,
                to: REGION,
                amount: 240
            }
        ));
        w.day = 7;
        w.service_loan();
        w.day = 14;
        w.service_loan();
        assert!(w.loan.defaulted);
        assert_eq!(w.credit.defaults, 1);
        assert_eq!(w.loan.principal, 240);
        assert_eq!(w.loan.interest, 24);
        w.day = 15;
        w.service_loan();
        assert_eq!(w.credit.missed, 2);
        assert!(w.trade(
            Purpose::Export,
            Action::Transfer {
                from: REGION,
                to: PRODUCER,
                amount: 100
            }
        ));
        w.day = 21;
        w.service_loan();
        assert_eq!(w.loan.principal, 200);
        assert_eq!(w.loan.interest, 0);
        assert_eq!(w.credit.principal_paid, 40);
        assert_eq!(w.credit.interest_paid, 24);
        assert_eq!(w.cash(LENDER), 124);
        assert!(w.loan.defaulted);
        assert_eq!(
            w.credit.originated,
            w.loan.principal + w.credit.principal_paid
        );
        assert_eq!(w.economy.total_cash(), w.initial_cash);
        assert_eq!(w.stats.firm_revenue, [0, 0]);
    }
    #[test]
    fn rejected_credit_and_snapshot_validation() {
        let mut w = CreditEconomy::new(Config {
            producer_cash: 0,
            lender_cash: 239,
            ..Config::default()
        })
        .unwrap();
        let cash = w.economy.clone();
        w.consider_credit(128);
        assert_eq!(w.economy, cash);
        assert_eq!(w.loan, Loan::default());
        assert_eq!(w.credit.denied, 1);
        assert!(w.balanced());
        assert!(CreditEconomy::new(Config {
            credit_limit: 241,
            ..Config::default()
        })
        .is_err());
        let mut model = CreditEconomy::new(Config::default()).unwrap();
        model
            .apply(Input::PlayerOrder {
                commodity: BREAD,
                quantity: 1,
            })
            .unwrap();
        let pending = model.clone();
        assert!(model
            .apply(Input::PlayerOrder {
                commodity: MILK,
                quantity: 1
            })
            .is_err());
        assert_eq!(pending, model);
        let bytes = model.snapshot();
        assert_eq!(CreditEconomy::restore(&bytes).unwrap(), model);
        assert!(CreditEconomy::restore(&bytes[..bytes.len() - 1]).is_err());
    }
}
