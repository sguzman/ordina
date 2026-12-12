//! E06 deterministic engineering ensemble; no changes to the ORDE0005 model.
use ordina_core::{
    circulation::{BREAD, HOUSEHOLDS, INPUT, PRODUCER, REGION},
    economy::{Action, Reject, MILK, RESIDENT, SHOP},
    regional::{
        bulletins, Config, Event, Input, Kind, Purpose, RegionalEconomy, Stats, LANDLORD, LENDER,
        SERVICE, SERVICES, UTILITY,
    },
};
use std::error::Error;

const SEEDS: [u64; 3] = [0, 7, 42];
const MODES: [&str; 5] = ["normal", "supply", "demand", "credit-open", "credit-closed"];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Case {
    seed: u64,
    budget: usize,
    days: u64,
    mode: &'static str,
    active: bool,
    regional_cash: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Parameters {
    pulse_capacity: u64,
    start: u64,
    end: u64,
    supply: u64,
    goods: u64,
    services: u64,
    cost: u64,
}
impl Case {
    fn params(self) -> Parameters {
        // Explicit sensitivity levels, not random draws or a stochastic population.
        match self.seed {
            0 => Parameters {
                pulse_capacity: 12,
                start: 31,
                end: 61,
                supply: 0,
                goods: 0,
                services: 0,
                cost: 8,
            },
            7 => Parameters {
                pulse_capacity: 6,
                start: 33,
                end: 63,
                supply: 3,
                goods: 1,
                services: 2,
                cost: 6,
            },
            42 => Parameters {
                pulse_capacity: 0,
                start: 35,
                end: 65,
                supply: 6,
                goods: 2,
                services: 4,
                cost: 10,
            },
            _ => unreachable!("declared ensemble seeds only"),
        }
    }
    fn config(self) -> Config {
        Config {
            regional_cash: self.regional_cash,
            household_cash: if self.budget == 0 {
                [8, 40, 100]
            } else {
                [49, 49, 50]
            },
            ..Config::default()
        }
    }
    fn controls(self, day: u64, w: &mut RegionalEconomy) -> Result<(), Reject> {
        let p = self.params();
        if day == 15 && p.pulse_capacity != 12 {
            w.apply(Input::SupplyCapacity(p.pulse_capacity))?;
        }
        if day == 16 && p.pulse_capacity != 12 {
            w.apply(Input::SupplyCapacity(12))?;
        }
        if day == p.start {
            match self.mode {
                "supply" => w.apply(Input::SupplyCapacity(p.supply))?,
                "demand" => w.apply(Input::ExportDemand {
                    goods: p.goods,
                    services: p.services,
                })?,
                "credit-open" | "credit-closed" => {
                    if self.mode == "credit-closed" {
                        w.apply(Input::CreditAccess(false))?;
                    }
                    w.apply(Input::InputPrice(p.cost))?;
                }
                "normal" => {}
                _ => unreachable!("declared modes only"),
            }
        }
        if day == p.end {
            match self.mode {
                "supply" => w.apply(Input::SupplyCapacity(12))?,
                "demand" => w.apply(Input::ExportDemand {
                    goods: 3,
                    services: 6,
                })?,
                "credit-open" | "credit-closed" => {
                    w.apply(Input::InputPrice(1))?;
                    w.apply(Input::CreditAccess(true))?;
                }
                "normal" => {}
                _ => unreachable!("declared modes only"),
            }
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Player {
    attempts: u64,
    successes: u64,
    units: u64,
    spending: u64,
    min_price: u64,
    max_price: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Outcome {
    world: RegionalEconomy,
    late_start: Stats,
    player: Player,
    quote_min: [u64; 2],
    quote_max: [u64; 2],
}
/// Independently reconstruct each published observation from the day's journal.
fn audit_day(
    events: &[Event],
    day: u64,
    player: &mut Player,
    quote_min: &mut [u64; 2],
    quote_max: &mut [u64; 2],
) {
    let mut imports = 0;
    let mut requested = [0; 3];
    let mut exports = [0; 3];
    let mut prices = [0; 2];
    let mut stock = [0; 2];
    let mut quotes = 0;
    let mut report_count = 0;
    let mut outcomes = 0;
    let mut retail_successes = 0;
    for e in events {
        match e.kind {
            Kind::Import(n) => imports += n,
            Kind::Export {
                commodity,
                quantity,
            } => {
                let i = if commodity == MILK {
                    0
                } else if commodity == BREAD {
                    1
                } else {
                    assert_eq!(commodity, SERVICE);
                    2
                };
                exports[i] += quantity;
            }
            Kind::ExportRequest {
                commodity,
                requested: n,
                fulfilled,
            } => {
                let i = if commodity == MILK {
                    0
                } else if commodity == BREAD {
                    1
                } else {
                    assert_eq!(commodity, SERVICE);
                    2
                };
                requested[i] += n;
                assert_eq!(fulfilled, exports[i]);
            }
            Kind::RetailQuote {
                commodity,
                price,
                available,
                ..
            } => {
                let i = usize::from(commodity == BREAD);
                assert!(commodity == MILK || commodity == BREAD);
                prices[i] = price;
                stock[i] = available;
                quotes += 1;
                quote_min[i] = quote_min[i].min(price);
                quote_max[i] = quote_max[i].max(price);
            }
            Kind::Trade {
                purpose: Purpose::Retail,
                action:
                    Action::Purchase {
                        buyer,
                        seller,
                        commodity,
                        quantity,
                        unit_price,
                    },
                result,
            } if buyer == RESIDENT => {
                assert_eq!(seller, SHOP);
                assert!(commodity == MILK || commodity == BREAD);
                assert_eq!(unit_price, prices[usize::from(commodity == BREAD)]);
                if result.is_ok() {
                    retail_successes += 1;
                    player.units += quantity;
                    player.spending += quantity * unit_price;
                    player.min_price = if player.min_price == 0 {
                        unit_price
                    } else {
                        player.min_price.min(unit_price)
                    };
                    player.max_price = player.max_price.max(unit_price);
                }
            }
            Kind::PlayerPurchase { paid, .. } => {
                player.attempts += 1;
                player.successes += u64::from(paid);
                outcomes += u64::from(paid);
            }
            Kind::PublicMarket(market) => {
                assert_eq!(e.day, day);
                assert_eq!(market.imported, imports);
                assert_eq!(market.export_requested, requested);
                assert_eq!(market.exported, exports);
                assert_eq!(market.prices, prices);
                assert_eq!(market.opening_stock, stock);
                report_count += 1;
            }
            _ => {}
        }
    }
    assert_eq!(quotes, 2);
    assert_eq!(report_count, 1);
    assert_eq!(outcomes, retail_successes);
}
fn run_case(case: Case) -> Result<Outcome, Reject> {
    let mut w = RegionalEconomy::new(case.config())?;
    let mut player = Player::default();
    let mut quote_min = [u64::MAX; 2];
    let mut quote_max = [0; 2];
    let mut late_start = Stats::default();
    for day in 1..=case.days {
        if day == case.days - 29 {
            late_start = w.stats();
        }
        let prior = w.events().len();
        case.controls(day, &mut w)?;
        if case.active && (day - 1).is_multiple_of(7) {
            let commodity = if ((day - 1) / 7).is_multiple_of(2) {
                MILK
            } else {
                BREAD
            };
            w.apply(Input::PlayerOrder {
                commodity,
                quantity: 3,
            })?;
        }
        w.apply(Input::Advance(1))?;
        assert!(w.balanced());
        audit_day(
            &w.events()[prior..],
            day,
            &mut player,
            &mut quote_min,
            &mut quote_max,
        );
        if day == case.days / 2 {
            let restored = RegionalEconomy::restore(&w.snapshot())?;
            assert_eq!(w, restored);
            w = restored;
        }
    }
    let saved = w.snapshot();
    assert_eq!(RegionalEconomy::restore(&saved)?, w);
    let reports = bulletins(w.events(), case.days);
    assert_eq!(reports.len() as u64, case.days);
    let cutoff = case.days / 2;
    assert_eq!(bulletins(w.events(), cutoff), reports[..cutoff as usize]);
    for (i, b) in reports.iter().enumerate() {
        assert_eq!(b.published_day, i as u64 + 1);
        assert_eq!(b.observed_day, b.published_day);
        let e = w.events()[(b.evidence_id - 1) as usize];
        assert_eq!(e.day, b.observed_day);
        assert_eq!(e.kind, Kind::PublicMarket(b.market));
    }
    assert_eq!(player.spending + w.economy().cash(RESIDENT).unwrap(), 100);
    assert_eq!(
        u128::from(player.units),
        u128::from(w.economy().stock(RESIDENT, MILK).unwrap())
            + u128::from(w.economy().stock(RESIDENT, BREAD).unwrap())
    );
    assert_eq!(
        player.attempts,
        if case.active {
            (case.days - 1) / 7 + 1
        } else {
            0
        }
    );
    Ok(Outcome {
        world: w,
        late_start,
        player,
        quote_min,
        quote_max,
    })
}
fn print_row(case: Case, o: &Outcome) {
    let w = &o.world;
    let p = case.params();
    let c = case.config();
    let s = w.stats();
    let r = w.regional_stats();
    let loan = w.loan();
    let credit = w.credit_stats();
    let h = w.household_stats();
    let e = w.economy();
    let cash = |id| e.cash(id).unwrap();
    let stock = |id, good| e.stock(id, good).unwrap();
    let jobs = w.jobs().map(|j| j.map_or(0, |id| id.0));
    let arrears = w.bills();
    let hh_cash = HOUSEHOLDS.map(cash);
    let hh_rent = arrears.map(|a| a[0]);
    let hh_utility = arrears.map(|a| a[1]);
    let shop = [stock(SHOP, MILK), stock(SHOP, BREAD)];
    let producer_stock = [stock(PRODUCER, MILK), stock(PRODUCER, BREAD)];
    let late = o.late_start;
    // Stable key-value records with numeric arrays, no runtime in deterministic output.
    let row=[
        format!("seed={} budget={} days={} mode={} active={} reserve={}",case.seed,case.budget,case.days,case.mode,case.active,case.regional_cash),
        format!("opening_hh={:?} pulse={} start={} end={} supply={} demand_goods={} demand_services={} cost={} lender_open={} credit_limit={} opening_firms={:?} opening_player=100",c.household_cash,p.pulse_capacity,p.start,p.end,p.supply,p.goods,p.services,p.cost,c.lender_cash,c.credit_limit,[c.producer_cash,c.shop_cash,c.service_cash]),
        format!("food={} unmet={} jobless={} shifts={:?} wages={} wage_arrears={} late_food={} late_jobless={} late_shifts={:?}",s.consumed[0]+s.consumed[1],s.unmet[0]+s.unmet[1],s.jobless_days,s.shifts,s.wage_paid,w.outstanding_wages(),s.consumed[0]+s.consumed[1]-late.consumed[0]-late.consumed[1],s.jobless_days-late.jobless_days,[s.shifts[0]-late.shifts[0],s.shifts[1]-late.shifts[1]]),
        format!("hh_cash={:?} hh_income={:?} hh_food={:?} hh_unmet={:?} hh_rent={:?} hh_utility={:?} hh_services={:?} jobs={:?}",hh_cash,h.map(|a|a.income),h.map(|a|a.food_servings),h.map(|a|a.unmet_food),hh_rent,hh_utility,h.map(|a|a.service_units),jobs),
        format!("firm_cash={:?} net_financial={} lender_cash={} principal={} interest={} originated={} principal_paid={} interest_paid={} missed={} defaults={} denied={}",[cash(PRODUCER),cash(SHOP),cash(SERVICES)],w.producer_net_financial_position(),cash(LENDER),loan.principal,loan.interest,credit.originated,credit.principal_paid,credit.interest_paid,credit.missed,credit.defaults,credit.denied),
        format!("prices={:?} quote_min={:?} quote_max={:?} shop_stock={:?} producer_stock={:?} provider_cash={:?}",w.prices(),o.quote_min,o.quote_max,shop,producer_stock,[cash(LANDLORD),cash(UTILITY)]),
        format!("imports={} raw_stock={} requested={:?} exports={:?} unfulfilled={:?} region_cash={} region_received={} region_spent={}",s.imported,stock(REGION,INPUT),r.requested,s.exported,r.unfulfilled,cash(REGION),r.cash_received,r.cash_spent),
        format!("player_attempts={} player_success={} player_failed={} player_units={} player_spent={} player_cash={} player_prices={:?}",o.player.attempts,o.player.successes,o.player.attempts-o.player.successes,o.player.units,o.player.spending,cash(RESIDENT),[o.player.min_price,o.player.max_price]),
        format!("events={} transactions={} snapshot_bytes={} cash_total={} balanced=true replay_equal=true public_days={}",w.events().len(),e.journal().len(),w.snapshot().len(),e.total_cash(),w.day())
    ].join(" ");
    println!("E06_ROW {row}");
}
pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    if args.len() != 1 {
        return Err("usage: ordina economic-review".into());
    }
    let mut count = 0;
    for seed in SEEDS {
        for budget in 0..2 {
            for days in [90, 365] {
                for mode in MODES {
                    for active in [false, true] {
                        let case = Case {
                            seed,
                            budget,
                            days,
                            mode,
                            active,
                            regional_cash: 20_000,
                        };
                        let result = run_case(case)?;
                        print_row(case, &result);
                        count += 1;
                    }
                }
            }
            // Matched low-reserve sensitivity, same seeds and budgets, idle long horizon.
            for mode in ["normal", "credit-open"] {
                let case = Case {
                    seed,
                    budget,
                    days: 365,
                    mode,
                    active: false,
                    regional_cash: 1500,
                };
                let result = run_case(case)?;
                print_row(case, &result);
                count += 1;
            }
        }
    }
    println!("E06_COMPLETE cases={count} balanced=true replay_equal=true public_audit=true");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Case {
        Case {
            seed: 0,
            budget: 0,
            days: 90,
            mode: "supply",
            active: false,
            regional_cash: 20_000,
        }
    }
    #[test]
    fn seeds_are_effective_and_replay_exact() {
        let a = fixture();
        let b = Case { seed: 7, ..a };
        let c = Case { seed: 42, ..a };
        assert_ne!(a.params(), b.params());
        assert_ne!(b.params(), c.params());
        let aa = run_case(a).unwrap();
        let bb = run_case(b).unwrap();
        let cc = run_case(c).unwrap();
        assert_ne!(aa.world.stats(), bb.world.stats());
        assert_ne!(bb.world.stats(), cc.world.stats());
        assert_eq!(aa, run_case(a).unwrap());
    }
    #[test]
    fn player_and_budget_counterfactuals() {
        let a = Case {
            mode: "normal",
            ..fixture()
        };
        let b = Case { active: true, ..a };
        let c = Case { budget: 1, ..a };
        assert_eq!(a.config(), b.config());
        assert_eq!(a.params(), b.params());
        assert_eq!(
            a.config().household_cash.iter().sum::<u64>(),
            c.config().household_cash.iter().sum::<u64>()
        );
        let idle = run_case(a).unwrap();
        let active = run_case(b).unwrap();
        assert_eq!(idle.player.attempts, 0);
        assert!(active.player.successes > 0);
        assert!(active.player.spending <= 100);
        assert_ne!(idle.world.household_stats(), active.world.household_stats());
        assert!(run_case(c).unwrap().world.balanced());
    }
    #[test]
    fn low_reserve_long_horizon_is_not_bailed_out() {
        let a = Case {
            mode: "normal",
            days: 365,
            ..fixture()
        };
        let b = Case {
            regional_cash: 1500,
            ..a
        };
        let full = run_case(a).unwrap();
        let low = run_case(b).unwrap();
        assert_eq!(
            full.world.economy().total_cash() - low.world.economy().total_cash(),
            18_500
        );
        assert!(low.world.stats().exported[0] < full.world.stats().exported[0]);
        assert!(low.world.balanced());
    }
}
