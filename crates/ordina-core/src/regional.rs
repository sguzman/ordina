//! E05 regional boundaries and evidence-backed public market observations.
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
const MAGIC: &[u8; 8] = b"ORDE0005";
const RECIRCULATION_MAGIC: &[u8; 8] = b"ORDE0006";
const PHASED_MAGIC: &[u8; 8] = b"ORDE0007";
const ROTATED_MAGIC: &[u8; 8] = b"ORDE0008";
const RECOVERY_MAGIC: &[u8; 8] = b"ORDE0009";
const OBSERVABILITY_MAGIC: &[u8; 8] = b"ORDE0010";
const RESTART_LOAN: u64 = 48;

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
    SupplyCapacity(u64),
    ExportDemand {
        goods: u64,
        services: u64,
    },
    CreditAccess(bool),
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
    ProviderMaintenance,
    ProviderSupplies,
    RecoveryDraw,
    RecoveryRepayment,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    InputPrice(u64),
    SupplyCapacity(u64),
    ExportDemand {
        goods: u64,
        services: u64,
    },
    CreditAccess(bool),
    ExportRequest {
        commodity: CommodityId,
        requested: u64,
        fulfilled: u64,
    },
    PublicMarket(PublicMarket),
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
    RecoveryDecision {
        borrower: AccountId,
        requested: u64,
        prospective_revenue: u64,
        approved: bool,
    },
    RecoveryOpened {
        borrower: AccountId,
        principal: u64,
        interest: u64,
        due_day: u64,
    },
    RecoveryInstallment {
        borrower: AccountId,
        principal: u64,
        interest: u64,
        paid: bool,
    },
    RecoveryDefault {
        borrower: AccountId,
        principal: u64,
        interest: u64,
    },
    FoodShortfall {
        household: AccountId,
        preferred: CommodityId,
    },
    RetailTurn {
        buyer: AccountId,
        round: u8,
        position: u8,
    },
    ProviderOrder {
        provider: AccountId,
        commodity: CommodityId,
        requested: u64,
        delivered: u64,
        unit_price: u64,
    },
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
/// Explicitly published boundary trade totals and opening retail conditions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicMarket {
    pub imported: u64,
    pub exported: [u64; 3],
    pub export_requested: [u64; 3],
    pub prices: [u64; 2],
    pub opening_stock: [u64; 2],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bulletin {
    pub evidence_id: u64,
    pub observed_day: u64,
    pub published_day: u64,
    pub market: PublicMarket,
}
/// Read-only whitelist: never projects private receipts, household or credit records.
pub fn bulletins(events: &[Event], as_of: u64) -> Vec<Bulletin> {
    events
        .iter()
        .filter(|e| e.day <= as_of)
        .filter_map(|e| {
            if let Kind::PublicMarket(market) = e.kind {
                Some(Bulletin {
                    evidence_id: e.id,
                    observed_day: e.day,
                    published_day: e.day,
                    market,
                })
            } else {
                None
            }
        })
        .collect()
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegionalStats {
    pub requested: [u128; 3],
    pub unfulfilled: [u128; 3],
    pub cash_received: u128,
    pub cash_spent: u128,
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
/// Weekly maintenance and supply procurement, separate from household needs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProviderStats {
    pub requested: [u64; 2],
    pub delivered: [u64; 2],
    pub spent: [u128; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Allocation {
    Legacy,
    PhasedFixed,
    Rotated,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionalEconomy {
    observability: bool,
    recovery: bool,
    service_debt: Loan,
    service_credit: CreditStats,
    allocation: Allocation,
    recirculation: bool,
    providers: ProviderStats,
    config: Config,
    economy: Economy,
    initial_cash: u128,
    day: u64,
    input_price: u64,
    supply_capacity: u64,
    export_demand: [u64; 2],
    credit_access: bool,
    regional: RegionalStats,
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
impl RegionalEconomy {
    pub fn new(config: Config) -> Result<Self, Reject> {
        Self::with_recirculation(config, false)
    }
    pub fn with_recirculation(config: Config, recirculation: bool) -> Result<Self, Reject> {
        Self::with_policy(config, recirculation, Allocation::Legacy, false, false)
    }
    pub fn with_allocation(config: Config, allocation: Allocation) -> Result<Self, Reject> {
        Self::with_policy(config, true, allocation, false, false)
    }
    pub fn with_recovery(config: Config) -> Result<Self, Reject> {
        Self::with_policy(config, true, Allocation::Rotated, true, false)
    }
    /// E11 successor: identical E10 economics plus private, event-level diagnostics.
    pub fn with_observability(config: Config) -> Result<Self, Reject> {
        Self::with_policy(config, true, Allocation::Rotated, true, true)
    }
    fn with_policy(
        config: Config,
        recirculation: bool,
        allocation: Allocation,
        recovery: bool,
        observability: bool,
    ) -> Result<Self, Reject> {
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
            observability,
            recovery,
            service_debt: Loan::default(),
            service_credit: CreditStats::default(),
            allocation,
            recirculation,
            providers: ProviderStats::default(),
            config,
            economy,
            initial_cash,
            day: 0,
            input_price: 1,
            supply_capacity: 12,
            export_demand: [3, 6],
            credit_access: true,
            regional: RegionalStats::default(),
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
    pub fn observability_enabled(&self) -> bool {
        self.observability
    }
    pub fn recovery_enabled(&self) -> bool {
        self.recovery
    }
    pub fn service_debt(&self) -> Loan {
        self.service_debt
    }
    pub fn service_credit(&self) -> CreditStats {
        self.service_credit
    }
    pub fn allocation(&self) -> Allocation {
        self.allocation
    }
    pub fn recirculation_enabled(&self) -> bool {
        self.recirculation
    }
    pub fn provider_stats(&self) -> ProviderStats {
        self.providers
    }
    pub fn config(&self) -> Config {
        self.config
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
    pub fn inputs(&self) -> &[Input] {
        &self.inputs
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
    pub fn regional_stats(&self) -> RegionalStats {
        self.regional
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
            && self.economy.total_stock(INPUT)
                + self.stats.input_used
                + u128::from(self.providers.delivered[1])
                == self.stats.imported
            && self.stats.input_used == self.stats.produced[0] + self.stats.produced[1]
            && [MILK, BREAD, SERVICE]
                .into_iter()
                .enumerate()
                .all(|(i, c)| {
                    self.economy.total_stock(c)
                        + self.stats.consumed[i]
                        + self.stats.exported[i]
                        + if i == 2 {
                            self.stats.expired + u128::from(self.providers.delivered[0])
                        } else {
                            0
                        }
                        == self.stats.produced[i]
                })
            && u128::from(self.config.regional_cash) + self.regional.cash_received
                == u128::from(self.cash(REGION)) + self.regional.cash_spent
            && (0..3).all(|i| {
                self.regional.requested[i] == self.regional.unfulfilled[i] + self.stats.exported[i]
            })
            && self.credit.originated == self.credit.principal_paid + self.loan.principal
            && self.credit.interest_accrued == self.credit.interest_paid + self.loan.interest
            && self.service_credit.originated
                == self.service_credit.principal_paid + self.service_debt.principal
            && self.service_credit.interest_accrued
                == self.service_credit.interest_paid + self.service_debt.interest
            && (!self.recovery
                || self.loan.principal + self.service_debt.principal <= self.config.credit_limit)
            && u128::from(self.config.lender_cash)
                + u128::from(self.credit.principal_paid)
                + u128::from(self.credit.interest_paid)
                + u128::from(self.service_credit.principal_paid)
                + u128::from(self.service_credit.interest_paid)
                == u128::from(self.cash(LENDER))
                    + u128::from(self.credit.originated)
                    + u128::from(self.service_credit.originated)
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
                u128::from(self.cash(id)) + self.providers.spent[b]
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
        if result.is_ok() {
            let receipt = self.economy.journal().last().expect("committed trade");
            if receipt.credit == REGION {
                self.regional.cash_received += u128::from(receipt.amount);
            }
            if receipt.debit == REGION {
                self.regional.cash_spent += u128::from(receipt.amount);
            }
        }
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
        self.regional.requested[index] += u128::from(limit);
        let mut fulfilled = 0;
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
            fulfilled = quantity;
            self.stats.exported[index] += u128::from(quantity);
            self.stats.firm_revenue[firm] += u128::from(quantity) * u128::from(price);
            self.emit(Kind::Export {
                commodity,
                quantity,
            });
        }
        self.regional.unfulfilled[index] += u128::from(limit - fulfilled);
        self.emit(Kind::ExportRequest {
            commodity,
            requested: limit,
            fulfilled,
        });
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
        let approved = self.credit_access
            && self.config.credit_limit >= requested + self.service_debt.principal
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
    // Only a funded current-day buyer signal, not a promise of future revenue.
    fn restart_revenue_signal(&self) -> u64 {
        let maintenance = if self.day.is_multiple_of(7) {
            (self.cash(LANDLORD).saturating_sub(10) / 3).min(6)
        } else {
            0
        };
        let exports = self.export_demand[1]
            .min(6 - maintenance)
            .min(self.cash(REGION) / 5);
        maintenance * 3 + exports * 5
    }

    fn consider_service_restart(&mut self, shift_cost: u64) {
        if !self.recovery
            || self.cash(SERVICES) >= shift_cost
            || self.service_credit.originated != 0
            || self.arrears[1].iter().any(|&v| v != 0)
        {
            return;
        }
        let prospective_revenue = self.restart_revenue_signal();
        let approved = prospective_revenue >= shift_cost
            && self.credit_access
            && self.config.credit_limit >= RESTART_LOAN + self.loan.principal
            && self.cash(LENDER) >= RESTART_LOAN
            && self.trade(
                Purpose::RecoveryDraw,
                Action::Transfer {
                    from: LENDER,
                    to: SERVICES,
                    amount: RESTART_LOAN,
                },
            );
        self.emit(Kind::RecoveryDecision {
            borrower: SERVICES,
            requested: RESTART_LOAN,
            prospective_revenue,
            approved,
        });
        if !approved {
            self.service_credit.denied += 1;
            return;
        }
        let interest = RESTART_LOAN.div_ceil(10);
        self.service_debt = Loan {
            principal: RESTART_LOAN,
            interest,
            next_due: self.day + 7,
            missed_consecutive: 0,
            defaulted: false,
        };
        self.service_credit.originated = RESTART_LOAN;
        self.service_credit.interest_accrued = interest;
        self.emit(Kind::RecoveryOpened {
            borrower: SERVICES,
            principal: RESTART_LOAN,
            interest,
            due_day: self.service_debt.next_due,
        });
    }

    fn settle_service_debt(&mut self) {
        if self.service_debt.principal == 0 || self.day < self.service_debt.next_due {
            return;
        }
        let principal = self.service_debt.principal.min(8);
        let interest = self.service_debt.interest;
        let paid = self.trade(
            Purpose::RecoveryRepayment,
            Action::Transfer {
                from: SERVICES,
                to: LENDER,
                amount: principal + interest,
            },
        );
        if paid {
            self.service_debt.principal -= principal;
            self.service_debt.interest -= interest;
            self.service_credit.principal_paid += principal;
            self.service_credit.interest_paid += interest;
            self.service_debt.missed_consecutive = 0;
        } else {
            self.service_credit.missed += 1;
            self.service_debt.missed_consecutive += 1;
            if self.service_debt.missed_consecutive >= 2 && !self.service_debt.defaulted {
                self.service_debt.defaulted = true;
                self.service_credit.defaults += 1;
                self.emit(Kind::RecoveryDefault {
                    borrower: SERVICES,
                    principal: self.service_debt.principal,
                    interest: self.service_debt.interest,
                });
            }
        }
        self.service_debt.next_due = if self.service_debt.principal == 0 {
            0
        } else {
            self.day + 7
        };
        self.emit(Kind::RecoveryInstallment {
            borrower: SERVICES,
            principal,
            interest,
            paid,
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
    fn procure_provider_needs(&mut self) {
        if !self.recirculation || !self.day.is_multiple_of(7) {
            return;
        }
        // Landlord buys up to six local maintenance service units; utility
        // purchases up to four raw supply units from the finite regional stock.
        // Both retain ten cash units and cannot spend absent revenue.
        let orders = [
            (
                LANDLORD,
                SERVICES,
                SERVICE,
                6,
                3,
                Purpose::ProviderMaintenance,
            ),
            (
                UTILITY,
                REGION,
                INPUT,
                4,
                self.input_price,
                Purpose::ProviderSupplies,
            ),
        ];
        for (i, (provider, seller, commodity, requested, price, purpose)) in
            orders.into_iter().enumerate()
        {
            self.providers.requested[i] += requested;
            let quantity = requested
                .min(self.stock(seller, commodity))
                .min(self.cash(provider).saturating_sub(10) / price);
            let mut delivered = 0;
            if quantity > 0 && self.purchase(purpose, provider, seller, commodity, quantity, price)
            {
                self.economy
                    .inventory_flow(provider, &[(commodity, quantity, 0)])
                    .expect("committed provider purchase");
                self.providers.delivered[i] += quantity;
                self.providers.spent[i] += u128::from(quantity) * u128::from(price);
                if i == 0 {
                    self.stats.firm_revenue[1] += u128::from(quantity) * u128::from(price);
                }
                delivered = quantity;
            }
            self.emit(Kind::ProviderOrder {
                provider,
                commodity,
                requested,
                delivered,
                unit_price: price,
            });
        }
    }
    fn player_retail_turn(&mut self) {
        if let Some((good, quantity)) = self.player_order.take() {
            let paid = self.retail_food(RESIDENT, usize::from(good == BREAD), quantity);
            self.emit(Kind::PlayerPurchase {
                commodity: good,
                quantity,
                paid,
            });
        }
    }
    fn household_food_turn(&mut self, worker: usize, preferred: usize) {
        let household = HOUSEHOLDS[worker];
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
            if self.observability {
                self.emit(Kind::FoodShortfall {
                    household,
                    preferred: GOODS[preferred],
                });
            }
        }
    }
    fn household_other_needs(&mut self, worker: usize) {
        let household = HOUSEHOLDS[worker];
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
    fn allocate_retail(&mut self) {
        if self.allocation == Allocation::Legacy {
            self.player_retail_turn();
            for (worker, order) in FOOD_ORDER.into_iter().enumerate() {
                for preferred in order {
                    self.household_food_turn(worker, preferred);
                }
                self.household_other_needs(worker);
            }
            return;
        }
        // Both experimental policies use identical food-first phases.
        // Fixed grants player first access; rotated cycles all four slots.
        let rotation = if self.allocation == Allocation::Rotated {
            (self.day.saturating_sub(1) % 4) as usize
        } else {
            0
        };
        for position in 0..4 {
            let slot = (position + rotation) % 4;
            let buyer = if slot == 0 {
                RESIDENT
            } else {
                HOUSEHOLDS[slot - 1]
            };
            self.emit(Kind::RetailTurn {
                buyer,
                round: 0,
                position: position as u8,
            });
            if slot == 0 {
                self.player_retail_turn();
            } else {
                self.household_food_turn(slot - 1, FOOD_ORDER[slot - 1][0]);
            }
        }
        let second_rotation = if self.allocation == Allocation::Rotated {
            (self.day.saturating_sub(1) % 3) as usize
        } else {
            0
        };
        for position in 0..3 {
            let worker = (position + second_rotation) % 3;
            self.emit(Kind::RetailTurn {
                buyer: HOUSEHOLDS[worker],
                round: 1,
                position: position as u8,
            });
            self.household_food_turn(worker, FOOD_ORDER[worker][1]);
        }
        // Fixed secondary service order isolates essential retail access.
        for worker in 0..HOUSEHOLDS.len() {
            self.household_other_needs(worker);
        }
    }
    fn step(&mut self) {
        self.day += 1;
        let previous = self.stats;
        let prior_regional = self.regional;
        // Prior earned wages get first claim on available cash.
        for firm in 0..2 {
            for worker in 0..3 {
                self.settle(firm, worker);
            }
        }
        self.service_loan();
        self.settle_service_debt();
        let imported = self.supply_capacity.min(12 - self.stock(REGION, INPUT));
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
        self.consider_service_restart(costs[1]);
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
            self.export(0, good, i, self.export_demand[0], 4);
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
        let opening_stock = [self.stock(SHOP, MILK), self.stock(SHOP, BREAD)];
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
        self.allocate_retail();
        self.procure_provider_needs();
        self.export(1, SERVICE, 2, self.export_demand[1], 5);
        let expired = self.stock(SERVICES, SERVICE);
        if expired > 0 {
            self.economy
                .inventory_flow(SERVICES, &[(SERVICE, expired, 0)])
                .expect("service expiry");
            self.stats.expired += u128::from(expired);
            self.emit(Kind::ExpiredService(expired));
        }
        // Daily publication is an explicit observation, not a projection of scenario controls.
        let market = PublicMarket {
            imported: (self.stats.imported - previous.imported) as u64,
            exported: std::array::from_fn(|i| {
                (self.stats.exported[i] - previous.exported[i]) as u64
            }),
            export_requested: std::array::from_fn(|i| {
                (self.regional.requested[i] - prior_regional.requested[i]) as u64
            }),
            prices: self.prices,
            opening_stock,
        };
        self.emit(Kind::PublicMarket(market));
        assert!(self.balanced(), "regional stock-flow invariant");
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
            Input::SupplyCapacity(value) => {
                if value > 12 {
                    return Err(Reject::InvalidSnapshot);
                }
                self.supply_capacity = value;
                self.emit(Kind::SupplyCapacity(value));
            }
            Input::ExportDemand { goods, services } => {
                if goods > 6 || services > 12 {
                    return Err(Reject::InvalidSnapshot);
                }
                self.export_demand = [goods, services];
                self.emit(Kind::ExportDemand { goods, services });
            }
            Input::CreditAccess(value) => {
                self.credit_access = value;
                self.emit(Kind::CreditAccess(value));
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
        let mut bytes = match self.allocation {
            Allocation::Rotated if self.observability => OBSERVABILITY_MAGIC,
            Allocation::Rotated if self.recovery => RECOVERY_MAGIC,
            Allocation::PhasedFixed => PHASED_MAGIC,
            Allocation::Rotated => ROTATED_MAGIC,
            Allocation::Legacy if self.recirculation => RECIRCULATION_MAGIC,
            Allocation::Legacy => MAGIC,
        }
        .to_vec();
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
                Input::SupplyCapacity(v) => (3, v, 0),
                Input::ExportDemand { goods, services } => (4, goods, services),
                Input::CreditAccess(v) => (5, u64::from(v), 0),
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
        if bytes.len() < 88 {
            return Err(Reject::InvalidSnapshot);
        }
        let (recirculation, allocation, recovery, observability) = match &bytes[..8] {
            magic if magic == MAGIC => (false, Allocation::Legacy, false, false),
            magic if magic == RECIRCULATION_MAGIC => (true, Allocation::Legacy, false, false),
            magic if magic == PHASED_MAGIC => (true, Allocation::PhasedFixed, false, false),
            magic if magic == ROTATED_MAGIC => (true, Allocation::Rotated, false, false),
            magic if magic == RECOVERY_MAGIC => (true, Allocation::Rotated, true, false),
            magic if magic == OBSERVABILITY_MAGIC => (true, Allocation::Rotated, true, true),
            _ => return Err(Reject::InvalidSnapshot),
        };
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
        let mut w = Self::with_policy(
            Config {
                regional_cash,
                producer_cash,
                shop_cash,
                service_cash,
                household_cash: [a, b, c],
                lender_cash,
                credit_limit,
            },
            recirculation,
            allocation,
            recovery,
            observability,
        )?;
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
                (3, v, 0) => Input::SupplyCapacity(v),
                (4, g, s) => Input::ExportDemand {
                    goods: g,
                    services: s,
                },
                (5, 0, 0) => Input::CreditAccess(false),
                (5, 1, 0) => Input::CreditAccess(true),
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
    fn run(shock: Option<Input>) -> RegionalEconomy {
        let mut w = RegionalEconomy::new(Config::default()).unwrap();
        w.apply(Input::Advance(30)).unwrap();
        if let Some(s) = shock {
            w.apply(s).unwrap();
        }
        w.apply(Input::Advance(30)).unwrap();
        w
    }
    #[test]
    fn supply_and_demand_are_distinct_boundary_paths() {
        let normal = run(None);
        let mut supply = run(Some(Input::SupplyCapacity(0)));
        let mut demand = run(Some(Input::ExportDemand {
            goods: 0,
            services: 0,
        }));
        assert_eq!(normal.stats().imported, 720);
        assert_eq!(supply.stats().imported, 360);
        assert_eq!(
            supply.regional_stats().requested,
            normal.regional_stats().requested
        );
        assert!(supply.regional_stats().unfulfilled[0] > normal.regional_stats().unfulfilled[0]);
        assert_eq!(demand.regional_stats().requested, [90, 90, 180]);
        assert_eq!(demand.stats().exported, [90, 90, 90]);
        assert!(demand.stats().imported > supply.stats().imported);
        assert!(demand.stats().shifts[0] < normal.stats().shifts[0]);
        for (w, control) in [
            (&mut supply, Input::SupplyCapacity(12)),
            (
                &mut demand,
                Input::ExportDemand {
                    goods: 3,
                    services: 6,
                },
            ),
        ] {
            let mut restored = RegionalEconomy::restore(&w.snapshot()).unwrap();
            for m in [&mut *w, &mut restored] {
                m.apply(control).unwrap();
                m.apply(Input::Advance(30)).unwrap();
                assert!(m.balanced());
            }
            assert_eq!(*w, restored);
            assert_eq!(
                RegionalEconomy::restore(&restored.snapshot()).unwrap(),
                restored
            );
        }
    }
    #[test]
    fn credit_conditions_change_loan_not_physical_delivery() {
        let mut open = RegionalEconomy::new(Config::default()).unwrap();
        open.apply(Input::Advance(30)).unwrap();
        let mut closed = open.clone();
        closed.apply(Input::CreditAccess(false)).unwrap();
        for w in [&mut open, &mut closed] {
            w.apply(Input::InputPrice(8)).unwrap();
            w.apply(Input::Advance(30)).unwrap();
            assert!(w.balanced());
        }
        assert_eq!(open.credit_stats().originated, 240);
        assert_eq!(closed.credit_stats().originated, 0);
        assert!(closed.credit_stats().denied > 0);
        assert_eq!(
            open.regional_stats().requested,
            closed.regional_stats().requested
        );
        assert!(open.stats().shifts[0] > closed.stats().shifts[0]);
        closed.apply(Input::CreditAccess(true)).unwrap();
        closed.apply(Input::InputPrice(1)).unwrap();
        closed.apply(Input::Advance(30)).unwrap();
        assert_eq!(
            RegionalEconomy::restore(&closed.snapshot()).unwrap(),
            closed
        );
    }
    #[test]
    fn public_daily_evidence_and_time_boundary() {
        let w = run(Some(Input::SupplyCapacity(0)));
        let before = w.snapshot();
        let public = bulletins(w.events(), 45);
        assert_eq!(public.len(), 45);
        assert_eq!(public[30].market.imported, 0);
        assert_eq!(public[30].market.export_requested, [3, 3, 6]);
        assert_eq!(public[30].market.opening_stock, [0, 0]);
        for report in &public {
            let e = w.events()[(report.evidence_id - 1) as usize];
            assert_eq!(e.kind, Kind::PublicMarket(report.market));
            assert_eq!(e.day, report.observed_day);
            assert_eq!(report.observed_day, report.published_day);
            assert!(report.published_day <= 45);
        }
        let all = bulletins(w.events(), 60);
        assert_eq!(all.len(), 60);
        assert_eq!(
            all.iter()
                .map(|b| u128::from(b.market.imported))
                .sum::<u128>(),
            w.stats().imported
        );
        assert_eq!(before, w.snapshot());
        assert_eq!(
            bulletins(RegionalEconomy::restore(&before).unwrap().events(), 45),
            public
        );
    }
    #[test]
    fn invalid_controls_and_finite_region() {
        let mut w = RegionalEconomy::new(Config {
            regional_cash: 0,
            producer_cash: 0,
            service_cash: 0,
            shop_cash: 0,
            credit_limit: 0,
            ..Config::default()
        })
        .unwrap();
        let before = w.clone();
        assert!(w.apply(Input::SupplyCapacity(13)).is_err());
        assert!(w
            .apply(Input::ExportDemand {
                goods: 7,
                services: 0
            })
            .is_err());
        assert_eq!(before, w);
        w.apply(Input::Advance(90)).unwrap();
        assert_eq!(w.stats().exported, [0; 3]);
        assert_eq!(w.regional_stats().unfulfilled, [270, 270, 540]);
        assert!(w.balanced());
        let bytes = w.snapshot();
        assert_eq!(RegionalEconomy::restore(&bytes).unwrap(), w);
        assert!(RegionalEconomy::restore(&bytes[..bytes.len() - 1]).is_err());
    }
}

#[cfg(test)]
mod recirculation_tests {
    use super::*;
    use crate::diagnostics::audit;

    #[test]
    fn matched_provider_expenditure() {
        for reserves in [1500, 20000] {
            for days in [90, 365] {
                for enabled in [false, true] {
                    let config = Config {
                        regional_cash: reserves,
                        ..Config::default()
                    };
                    let opening = RegionalEconomy::with_recirculation(config, enabled).unwrap();
                    let mut world = opening.clone();
                    world.apply(Input::Advance(days / 2)).unwrap();
                    let mut restored = RegionalEconomy::restore(&world.snapshot()).unwrap();
                    world.apply(Input::Advance(days - days / 2)).unwrap();
                    restored.apply(Input::Advance(days - days / 2)).unwrap();
                    assert_eq!(world, restored);
                    assert!(world.balanced());
                    let report = audit(&opening, &world).unwrap();
                    let p = world.provider_stats();
                    let mut verified = ProviderStats::default();
                    for event in world.events() {
                        if let Kind::ProviderOrder {
                            provider,
                            requested,
                            delivered,
                            unit_price,
                            ..
                        } = event.kind
                        {
                            let i = usize::from(provider == UTILITY);
                            assert!(event.day.is_multiple_of(7));
                            assert!(delivered <= requested);
                            verified.requested[i] += requested;
                            verified.delivered[i] += delivered;
                            verified.spent[i] += u128::from(delivered) * u128::from(unit_price);
                        }
                    }
                    assert_eq!(verified, p);
                    if enabled {
                        assert_eq!(p.requested, [days / 7 * 6, days / 7 * 4]);
                        assert_eq!(&world.snapshot()[..8], RECIRCULATION_MAGIC);
                    } else {
                        assert_eq!(p, ProviderStats::default());
                        assert_eq!(&world.snapshot()[..8], MAGIC);
                    }
                    assert_eq!(RegionalEconomy::restore(&world.snapshot()).unwrap(), world);
                    println!(
                        "E08_ROW reserves={reserves} days={days} enabled={enabled} providers={p:?} bills={:?} audit={report:?}",
                        world.bills()
                    );
                }
            }
        }
    }

    #[test]
    fn no_provider_purchase_without_funds_or_supply() {
        let mut world = RegionalEconomy::with_recirculation(
            Config {
                regional_cash: 0,
                producer_cash: 0,
                shop_cash: 0,
                service_cash: 0,
                household_cash: [0; 3],
                lender_cash: 0,
                credit_limit: 0,
            },
            true,
        )
        .unwrap();
        world.apply(Input::SupplyCapacity(0)).unwrap();
        world.apply(Input::Advance(14)).unwrap();
        assert_eq!(world.provider_stats().requested, [12, 8]);
        assert_eq!(world.provider_stats().delivered, [0, 0]);
        assert_eq!(world.provider_stats().spent, [0, 0]);
        assert!(world.balanced());
    }
}

#[cfg(test)]
mod allocation_tests {
    use super::*;
    use crate::diagnostics::audit;

    #[test]
    fn scarce_stock_rotates_first_household() {
        for (day, expected) in [(1, 0), (3, 1), (4, 2)] {
            let mut world = RegionalEconomy::with_allocation(
                Config {
                    household_cash: [100; 3],
                    ..Config::default()
                },
                Allocation::Rotated,
            )
            .unwrap();
            world.day = day;
            world.economy.inventory_flow(SHOP, &[(MILK, 0, 1)]).unwrap();
            world.allocate_retail();
            let food = world.household_stats().map(|h| h.food_servings);
            assert_eq!(food.iter().sum::<u64>(), 1);
            assert_eq!(food[expected], 1);
            assert_eq!(world.economy.total_stock(MILK), 0);
        }
    }

    #[test]
    fn matched_allocation_evidence() {
        for days in [90, 365] {
            for constrained in [false, true] {
                for player in [false, true] {
                    for allocation in [
                        Allocation::Legacy,
                        Allocation::PhasedFixed,
                        Allocation::Rotated,
                    ] {
                        let opening = RegionalEconomy::with_allocation(
                            Config {
                                household_cash: [49, 49, 50],
                                ..Config::default()
                            },
                            allocation,
                        )
                        .unwrap();
                        let mut world = opening.clone();
                        for day in 1..=days {
                            if constrained && day == 31 {
                                world.apply(Input::SupplyCapacity(3)).unwrap();
                            }
                            if constrained && day == 61 {
                                world.apply(Input::SupplyCapacity(12)).unwrap();
                            }
                            if player && day % 7 == 1 {
                                let commodity = if day % 2 == 1 { MILK } else { BREAD };
                                world
                                    .apply(Input::PlayerOrder {
                                        commodity,
                                        quantity: 3,
                                    })
                                    .unwrap();
                            }
                            world.apply(Input::Advance(1)).unwrap();
                            if day == days / 2 {
                                let restored = RegionalEconomy::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        assert!(world.balanced());
                        assert_eq!(RegionalEconomy::restore(&world.snapshot()).unwrap(), world);
                        let report = audit(&opening, &world).unwrap();
                        assert_eq!(report.food_servings + report.unmet_food, days * 6);
                        let households = world.household_stats();
                        let mut player_success = 0;
                        let mut player_failure = 0;
                        let mut turns = 0;
                        for event in world.events() {
                            match event.kind {
                                Kind::PlayerPurchase { paid: true, .. } => player_success += 1,
                                Kind::PlayerPurchase { paid: false, .. } => player_failure += 1,
                                Kind::RetailTurn { .. } => turns += 1,
                                _ => {}
                            }
                        }
                        assert_eq!(
                            player_success + player_failure,
                            if player { days.div_ceil(7) } else { 0 }
                        );
                        assert_eq!(
                            turns,
                            if allocation == Allocation::Legacy {
                                0
                            } else {
                                days * 7
                            }
                        );
                        println!(
                            "E09_ROW days={days} constrained={constrained} player={player} allocation={allocation:?} player_success={player_success} player_failure={player_failure} prices={:?} bills={:?} households={households:?} audit={report:?}",
                            world.prices(),
                            world.bills()
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    use crate::diagnostics::audit;

    #[test]
    fn restart_gates_and_shared_lender() {
        for (regional_cash, lender_cash, producer_cash, access, expected) in [
            (20_000, 300, 100, true, 48),
            (0, 300, 100, true, 0),
            (20_000, 40, 100, true, 0),
            (20_000, 300, 100, false, 0),
            (20_000, 260, 0, true, 0),
        ] {
            let mut world = RegionalEconomy::with_recovery(Config {
                regional_cash,
                lender_cash,
                producer_cash,
                service_cash: 0,
                ..Config::default()
            })
            .unwrap();
            world.apply(Input::CreditAccess(access)).unwrap();
            world.apply(Input::Advance(1)).unwrap();
            assert_eq!(world.service_credit().originated, expected);
            if expected > 0 {
                assert!(world.stats().shifts[1] > 0);
            }
            if producer_cash == 0 {
                assert_eq!(world.credit_stats().originated, 240);
            }
            assert!(world.balanced());
        }
    }

    #[test]
    fn funded_restart_repayment_and_default() {
        let config = Config {
            service_cash: 0,
            ..Config::default()
        };
        let mut healthy = RegionalEconomy::with_recovery(config).unwrap();
        healthy.apply(Input::Advance(90)).unwrap();
        assert_eq!(healthy.service_credit().originated, RESTART_LOAN);
        assert_eq!(healthy.service_credit().principal_paid, RESTART_LOAN);
        assert_eq!(healthy.service_debt().principal, 0);
        assert!(healthy.balanced());

        let mut distressed = RegionalEconomy::with_recovery(config).unwrap();
        distressed.apply(Input::Advance(1)).unwrap();
        assert_eq!(distressed.service_credit().originated, RESTART_LOAN);
        // Explicitly drain operating liquidity for a controlled debt test.
        // The transfer has a real counterparty and is not a hidden write-off.
        let cash = distressed.cash(SERVICES);
        assert!(distressed.trade(
            Purpose::OperatingCost,
            Action::Transfer {
                from: SERVICES,
                to: REGION,
                amount: cash,
            },
        ));
        distressed.day = distressed.service_debt.next_due;
        distressed.settle_service_debt();
        distressed.day = distressed.service_debt.next_due;
        distressed.settle_service_debt();
        assert!(distressed.service_debt().defaulted);
        assert_eq!(distressed.service_debt().principal, RESTART_LOAN);
        assert_eq!(distressed.service_credit().defaults, 1);
        assert_eq!(distressed.service_credit().principal_paid, 0);
    }

    #[test]
    fn matched_recovery_evidence() {
        for reserves in [1500, 20_000] {
            for days in [90, 365] {
                for mode in 0..4 {
                    for recovery in [false, true] {
                        let config = Config {
                            regional_cash: reserves,
                            service_cash: if mode == 3 { 0 } else { 100 },
                            ..Config::default()
                        };
                        let opening = if recovery {
                            RegionalEconomy::with_recovery(config)
                        } else {
                            RegionalEconomy::with_allocation(config, Allocation::Rotated)
                        }
                        .unwrap();
                        let mut world = opening.clone();
                        let mut late_shifts = 0;
                        for day in 1..=days {
                            if day == 31 && mode == 1 {
                                world.apply(Input::SupplyCapacity(3)).unwrap();
                            }
                            if day == 61 && mode == 1 {
                                world.apply(Input::SupplyCapacity(12)).unwrap();
                            }
                            if day == 31 && mode == 2 {
                                world.apply(Input::CreditAccess(false)).unwrap();
                                world
                                    .apply(Input::ExportDemand {
                                        goods: 0,
                                        services: 0,
                                    })
                                    .unwrap();
                            }
                            if day == 61 && mode == 2 {
                                world.apply(Input::CreditAccess(true)).unwrap();
                                world
                                    .apply(Input::ExportDemand {
                                        goods: 3,
                                        services: 6,
                                    })
                                    .unwrap();
                            }
                            let previous = world.stats().shifts[1];
                            world.apply(Input::Advance(1)).unwrap();
                            if day > days - 30 {
                                late_shifts += world.stats().shifts[1] - previous;
                            }
                            if day == days / 2 {
                                let restored = RegionalEconomy::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        assert!(world.balanced());
                        assert_eq!(RegionalEconomy::restore(&world.snapshot()).unwrap(), world);
                        let report = audit(&opening, &world).unwrap();
                        println!(
                            "E10_ROW reserves={reserves} days={days} mode={mode} recovery={recovery} late_shifts={late_shifts} shifts={:?} service_debt={:?} service_credit={:?} producer_debt={:?} producer_credit={:?} bills={:?} audit={report:?}",
                            world.stats().shifts,
                            world.service_debt(),
                            world.service_credit(),
                            world.loan(),
                            world.credit_stats(),
                            world.bills()
                        );
                    }
                }
            }
        }
    }
}
