//! E12 final integrated policy/version review. No economic behavior changes.
#[cfg(test)]
mod tests {
    use crate::circulation::REGION;
    use crate::diagnostics::audit;
    use crate::economy::Reject;
    use crate::regional::{Allocation, Config, Input, RegionalEconomy, SERVICES};

    fn legacy(config: Config) -> Result<RegionalEconomy, Reject> {
        RegionalEconomy::new(config)
    }
    fn recirculation(config: Config) -> Result<RegionalEconomy, Reject> {
        RegionalEconomy::with_recirculation(config, true)
    }
    fn phased(config: Config) -> Result<RegionalEconomy, Reject> {
        RegionalEconomy::with_allocation(config, Allocation::PhasedFixed)
    }
    fn rotated(config: Config) -> Result<RegionalEconomy, Reject> {
        RegionalEconomy::with_allocation(config, Allocation::Rotated)
    }
    fn recovery(config: Config) -> Result<RegionalEconomy, Reject> {
        RegionalEconomy::with_recovery(config)
    }
    fn observable(config: Config) -> Result<RegionalEconomy, Reject> {
        RegionalEconomy::with_observability(config)
    }

    type PolicyConstructor = fn(Config) -> Result<RegionalEconomy, Reject>;
    type PolicyCase = (&'static str, &'static [u8; 8], PolicyConstructor);

    #[test]
    fn integrated_policy_matrix() {
        let policies: [PolicyCase; 6] = [
            &str,
            &[u8; 8],
            fn(Config) -> Result<RegionalEconomy, Reject>,
        ); 6] = [
            ("ORDE0005", b"ORDE0005", legacy),
            ("ORDE0006", b"ORDE0006", recirculation),
            ("ORDE0007", b"ORDE0007", phased),
            ("ORDE0008", b"ORDE0008", rotated),
            ("ORDE0009", b"ORDE0009", recovery),
            ("ORDE0010", b"ORDE0010", observable),
        ];

        let mut cases = 0;
        for reserves in [1_500, 20_000] {
            for days in [90, 365] {
                for shock in [false, true] {
                    for (version, magic, constructor) in policies {
                        let opening = constructor(Config {
                            regional_cash: reserves,
                            ..Config::default()
                        })
                        .unwrap();
                        assert_eq!(&opening.snapshot()[..8], magic);
                        let mut live = opening.clone();
                        let mut resumed: Option<RegionalEconomy> = None;

                        for day in 1..=days {
                            let changes: &[Input] = if shock && day == 31 {
                                &[
                                    Input::SupplyCapacity(3),
                                    Input::CreditAccess(false),
                                    Input::ExportDemand {
                                        goods: 0,
                                        services: 0,
                                    },
                                ]
                            } else if shock && day == 61 {
                                &[
                                    Input::SupplyCapacity(12),
                                    Input::CreditAccess(true),
                                    Input::ExportDemand {
                                        goods: 3,
                                        services: 6,
                                    },
                                ]
                            } else {
                                &[]
                            };
                            for &input in changes {
                                live.apply(input).unwrap();
                                if let Some(restored) = resumed.as_mut() {
                                    restored.apply(input).unwrap();
                                }
                            }
                            live.apply(Input::Advance(1)).unwrap();
                            if let Some(restored) = resumed.as_mut() {
                                restored.apply(Input::Advance(1)).unwrap();
                            }
                            if day == days / 2 {
                                let checkpoint =
                                    RegionalEconomy::restore(&live.snapshot()).unwrap();
                                assert_eq!(live, checkpoint);
                                resumed = Some(checkpoint);
                            }
                        }

                        let resumed = resumed.expect("midpoint checkpoint created");
                        assert_eq!(live, resumed);
                        assert!(live.balanced());
                        assert_eq!(&live.snapshot()[..8], magic);
                        let report = audit(&opening, &live).unwrap();
                        let households = live.household_stats();
                        let food: u64 = households.iter().map(|h| h.food_servings).sum();
                        let unmet: u64 = households.iter().map(|h| h.unmet_food).sum();
                        let arrears: u64 = live.bills().iter().flatten().sum();
                        let region_cash = live.economy().cash(REGION).unwrap();
                        let service_cash = live.economy().cash(SERVICES).unwrap();
                        assert_eq!(food + unmet, days * 6);
                        assert_eq!(report.end_day, days);
                        assert_eq!(report.accounts.len(), 11);
                        println!(
                            "E12_ROW version={version} reserves={reserves} days={days} shock={shock} food={food} unmet={unmet} jobless={} producer_shifts={} service_shifts={} arrears={arrears} region_cash={region_cash} service_cash={service_cash} producer_debt={} service_debt={} provider_spend={:?} receipts={} balanced=true replay_equal=true",
                            live.stats().jobless_days,
                            live.stats().shifts[0],
                            live.stats().shifts[1],
                            live.loan().principal,
                            live.service_debt().principal,
                            live.provider_stats().spent,
                            report.committed
                        );
                        cases += 1;
                    }
                }
            }
        }
        assert_eq!(cases, 48);
    }
}
