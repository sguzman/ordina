//! E11 private causal observability. Findings describe recorded mechanisms,
//! never infer intent or treat a model counterfactual as observed fact.
use crate::circulation::{HOUSEHOLDS, PRODUCER};
use crate::diagnostics::{audit, AuditError};
use crate::economy::{AccountId, Action, CommandId, CommodityId, Reject};
use crate::regional::{Kind, Purpose, RegionalEconomy, LANDLORD, UTILITY};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvidenceRef {
    pub event_id: u64,
    pub day: u64,
    pub receipt_id: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    FoodShortfall {
        household: AccountId,
        preferred: CommodityId,
    },
    UnpaidBill {
        household: AccountId,
        biller: AccountId,
    },
    BusinessOfferUnfunded {
        firm: AccountId,
    },
    LoanDefault {
        borrower: AccountId,
    },
    ProviderOrderShortfall {
        provider: AccountId,
        commodity: CommodityId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Explanation {
    RetailInsufficientFundsObserved,
    RetailInsufficientStockObserved,
    RetailMixedRejectionsObserved,
    NoMatchingRetailEvidence,
    BillInsufficientFundsObserved,
    NoMatchingBillEvidence,
    BillArrearsUnpaidPortionNotRecorded,
    OperatingCashBelowSlotCost,
    DefaultAfterTwoRecordedMisses,
    DefaultWithoutTwoRecordedMisses,
    ProviderInsufficientFundsObserved,
    ProviderInsufficientStockObserved,
    ProviderShortfallCauseUnresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingDependency {
    MatchingRetailAttempt,
    MealLevelEventUnavailable,
    MatchingBillTransfer,
    UnpaidBillAmountPerDueEvent,
    TwoMissedInstallments,
    ProviderPreOrderCashAndInventory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub day: u64,
    pub outcome: Outcome,
    pub explanation: Explanation,
    pub evidence: Vec<EvidenceRef>,
    pub missing: Vec<MissingDependency>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PublicSummary {
    /// Counts are findings/events, never unique people.
    pub food_shortfall_events: u64,
    pub retail_funds_rejections: u64,
    pub retail_stock_rejections: u64,
    pub unpaid_bill_events: u64,
    pub unfunded_business_offers: u64,
    pub loan_defaults: u64,
    pub provider_shortfalls: u64,
    pub unresolved_findings: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceReport {
    pub start_day: u64,
    pub end_day: u64,
    pub findings: Vec<Finding>,
    pub public_summary: PublicSummary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceError {
    InvalidWindow(AuditError),
    ReceiptMismatch,
}

#[derive(Debug, Clone, Copy)]
struct TradeRecord {
    event_index: usize,
    evidence: EvidenceRef,
    purpose: Purpose,
    action: Action,
    rejection: Option<Reject>,
}

fn ref_for(event_id: u64, day: u64, receipt_id: Option<CommandId>) -> EvidenceRef {
    EvidenceRef {
        event_id,
        day,
        receipt_id: receipt_id.map(|id| id.0),
    }
}

fn summary(findings: &[Finding]) -> PublicSummary {
    let mut out = PublicSummary::default();
    for finding in findings {
        match finding.outcome {
            Outcome::FoodShortfall { .. } => {
                out.food_shortfall_events += 1;
                match finding.explanation {
                    Explanation::RetailInsufficientFundsObserved => {
                        out.retail_funds_rejections += 1;
                    }
                    Explanation::RetailInsufficientStockObserved => {
                        out.retail_stock_rejections += 1;
                    }
                    Explanation::RetailMixedRejectionsObserved => {
                        out.retail_funds_rejections += 1;
                        out.retail_stock_rejections += 1;
                    }
                    _ => {}
                }
            }
            Outcome::UnpaidBill { .. } => out.unpaid_bill_events += 1,
            Outcome::BusinessOfferUnfunded { .. } => out.unfunded_business_offers += 1,
            Outcome::LoanDefault { .. } => out.loan_defaults += 1,
            Outcome::ProviderOrderShortfall { .. } => out.provider_shortfalls += 1,
        }
        if !finding.missing.is_empty()
            || matches!(
                finding.explanation,
                Explanation::NoMatchingRetailEvidence
                    | Explanation::NoMatchingBillEvidence
                    | Explanation::BillArrearsUnpaidPortionNotRecorded
                    | Explanation::DefaultWithoutTwoRecordedMisses
                    | Explanation::ProviderShortfallCauseUnresolved
            )
        {
            out.unresolved_findings += 1;
        }
    }
    out
}

/// Trace one observed checkpoint window. All receipts must reconcile with
/// successful trade events; unlinked or missing dependencies remain unresolved.
pub fn trace(open: &RegionalEconomy, close: &RegionalEconomy) -> Result<TraceReport, TraceError> {
    audit(open, close).map_err(TraceError::InvalidWindow)?;
    let event_offset = open.events().len();
    let receipt_offset = open.economy().journal().len();
    let events = &close.events()[event_offset..];
    let receipts = &close.economy().journal()[receipt_offset..];
    let mut receipt_iter = receipts.iter();
    let mut trades = Vec::new();

    for (offset, event) in events.iter().enumerate() {
        if let Kind::Trade {
            purpose,
            action,
            result,
        } = event.kind
        {
            let (receipt_id, rejection) = match result {
                Ok(id) => {
                    let receipt = receipt_iter.next().ok_or(TraceError::ReceiptMismatch)?;
                    if receipt.command.id != id
                        || receipt.command.action != action
                        || receipt.tick != event.day
                    {
                        return Err(TraceError::ReceiptMismatch);
                    }
                    (Some(id), None)
                }
                Err(reason) => (None, Some(reason)),
            };
            trades.push(TradeRecord {
                event_index: event_offset + offset,
                evidence: ref_for(event.id, event.day, receipt_id),
                purpose,
                action,
                rejection,
            });
        }
    }
    if receipt_iter.next().is_some() {
        return Err(TraceError::ReceiptMismatch);
    }

    let mut findings = Vec::new();
    for (offset, event) in events.iter().enumerate() {
        let index = event_offset + offset;
        match event.kind {
            Kind::FoodShortfall {
                household,
                preferred,
            } => {
                let turn_start = close.events()[..index]
                    .iter()
                    .rposition(|prior| {
                        prior.day == event.day
                            && matches!(
                                prior.kind,
                                Kind::RetailTurn { buyer, .. } if buyer == household
                            )
                    })
                    .map(|i| i + 1);
                let attempts: Vec<_> = trades
                    .iter()
                    .filter(|trade| {
                        trade.event_index < index
                            && trade.event_index >= turn_start.unwrap_or(index)
                            && trade.evidence.day == event.day
                            && trade.purpose == Purpose::Retail
                            && matches!(
                                trade.action,
                                Action::Purchase { buyer, .. } if buyer == household
                            )
                    })
                    .collect();
                let funds = attempts
                    .iter()
                    .any(|trade| trade.rejection == Some(Reject::InsufficientFunds));
                let stock = attempts
                    .iter()
                    .any(|trade| trade.rejection == Some(Reject::InsufficientStock));
                let explanation = match (funds, stock) {
                    (true, true) => Explanation::RetailMixedRejectionsObserved,
                    (true, false) => Explanation::RetailInsufficientFundsObserved,
                    (false, true) => Explanation::RetailInsufficientStockObserved,
                    (false, false) => Explanation::NoMatchingRetailEvidence,
                };
                let mut evidence = vec![ref_for(event.id, event.day, None)];
                evidence.extend(attempts.iter().map(|trade| trade.evidence));
                findings.push(Finding {
                    day: event.day,
                    outcome: Outcome::FoodShortfall {
                        household,
                        preferred,
                    },
                    explanation,
                    evidence,
                    missing: if attempts.is_empty() {
                        vec![MissingDependency::MatchingRetailAttempt]
                    } else {
                        Vec::new()
                    },
                });
            }
            Kind::BillSettlement {
                household,
                biller,
                amount: _,
                paid: false,
            } => {
                let attempt = trades.iter().rev().find(|trade| {
                    trade.event_index < index
                        && trade.evidence.day == event.day
                        && trade.purpose == Purpose::Bill
                        && matches!(
                            trade.action,
                            Action::Transfer { from, to, .. }
                                if from == household && to == biller
                        )
                });
                let explanation = if attempt
                    .is_some_and(|trade| trade.rejection == Some(Reject::InsufficientFunds))
                {
                    Explanation::BillInsufficientFundsObserved
                } else {
                    Explanation::NoMatchingBillEvidence
                };
                let mut evidence = vec![ref_for(event.id, event.day, None)];
                if let Some(trade) = attempt {
                    evidence.push(trade.evidence);
                }
                findings.push(Finding {
                    day: event.day,
                    outcome: Outcome::UnpaidBill { household, biller },
                    explanation,
                    evidence,
                    missing: if attempt.is_none() {
                        vec![MissingDependency::MatchingBillTransfer]
                    } else {
                        Vec::new()
                    },
                });
            }
            Kind::Offer {
                firm,
                slots: 0,
                available_cash,
                cost_per_slot,
                ..
            } if available_cash < cost_per_slot => {
                findings.push(Finding {
                    day: event.day,
                    outcome: Outcome::BusinessOfferUnfunded { firm },
                    explanation: Explanation::OperatingCashBelowSlotCost,
                    evidence: vec![ref_for(event.id, event.day, None)],
                    missing: Vec::new(),
                });
            }
            Kind::Default { .. } => {
                push_default(
                    &mut findings,
                    close,
                    index,
                    event.id,
                    event.day,
                    PRODUCER,
                    false,
                );
            }
            Kind::RecoveryDefault { borrower, .. } => {
                push_default(
                    &mut findings,
                    close,
                    index,
                    event.id,
                    event.day,
                    borrower,
                    true,
                );
            }
            Kind::ProviderOrder {
                provider,
                commodity,
                requested,
                delivered,
                ..
            } if delivered < requested => {
                let purpose = if provider == crate::regional::LANDLORD {
                    Purpose::ProviderMaintenance
                } else {
                    Purpose::ProviderSupplies
                };
                let attempt = trades.iter().rev().find(|trade| {
                    trade.event_index < index
                        && trade.evidence.day == event.day
                        && trade.purpose == purpose
                        && matches!(
                            trade.action,
                            Action::Purchase { buyer, commodity: c, .. }
                                if buyer == provider && c == commodity
                        )
                });
                let explanation = match attempt.and_then(|trade| trade.rejection) {
                    Some(Reject::InsufficientFunds) => {
                        Explanation::ProviderInsufficientFundsObserved
                    }
                    Some(Reject::InsufficientStock) => {
                        Explanation::ProviderInsufficientStockObserved
                    }
                    _ => Explanation::ProviderShortfallCauseUnresolved,
                };
                let mut evidence = vec![ref_for(event.id, event.day, None)];
                if let Some(trade) = attempt {
                    evidence.push(trade.evidence);
                }
                findings.push(Finding {
                    day: event.day,
                    outcome: Outcome::ProviderOrderShortfall {
                        provider,
                        commodity,
                    },
                    explanation,
                    evidence,
                    missing: if matches!(explanation, Explanation::ProviderShortfallCauseUnresolved)
                    {
                        vec![MissingDependency::ProviderPreOrderCashAndInventory]
                    } else {
                        Vec::new()
                    },
                });
            }
            _ => {}
        }
    }

    // The simulation records bill due and successful settlements, but does not
    // emit an explicit unpaid settlement. Outstanding arrears are observed at
    // the checkpoint; the exact unpaid portion per due event remains unresolved.
    let before_bills = open.bills();
    let after_bills = close.bills();
    for household_index in 0..HOUSEHOLDS.len() {
        for bill_index in 0..2 {
            if after_bills[household_index][bill_index] > before_bills[household_index][bill_index]
            {
                let household = HOUSEHOLDS[household_index];
                let biller = if bill_index == 0 { LANDLORD } else { UTILITY };
                let evidence = events
                    .iter()
                    .filter_map(|event| match event.kind {
                        Kind::BillDue {
                            household: id,
                            biller: to,
                            ..
                        }
                        | Kind::BillSettlement {
                            household: id,
                            biller: to,
                            ..
                        } if id == household && to == biller => {
                            Some(ref_for(event.id, event.day, None))
                        }
                        _ => None,
                    })
                    .collect();
                findings.push(Finding {
                    day: close.day(),
                    outcome: Outcome::UnpaidBill { household, biller },
                    explanation: Explanation::BillArrearsUnpaidPortionNotRecorded,
                    evidence,
                    missing: vec![MissingDependency::UnpaidBillAmountPerDueEvent],
                });
            }
        }
    }

    // Legacy policies have no per-meal event. Report household deltas without
    // fabricating event IDs or assigning a cause.
    if !close.observability_enabled() {
        for (i, (before, after)) in open
            .household_stats()
            .iter()
            .zip(close.household_stats().iter())
            .enumerate()
        {
            if after.unmet_food > before.unmet_food {
                findings.push(Finding {
                    day: close.day(),
                    outcome: Outcome::FoodShortfall {
                        household: HOUSEHOLDS[i],
                        preferred: crate::circulation::GOODS[0],
                    },
                    explanation: Explanation::NoMatchingRetailEvidence,
                    evidence: Vec::new(),
                    missing: vec![MissingDependency::MealLevelEventUnavailable],
                });
            }
        }
    }

    findings.sort_by_key(|finding| {
        (
            finding.day,
            match finding.outcome {
                Outcome::FoodShortfall { household, .. } => household.0,
                Outcome::UnpaidBill { household, .. } => household.0,
                Outcome::BusinessOfferUnfunded { firm } => firm.0,
                Outcome::LoanDefault { borrower } => borrower.0,
                Outcome::ProviderOrderShortfall { provider, .. } => provider.0,
            },
        )
    });
    let public_summary = summary(&findings);
    Ok(TraceReport {
        start_day: open.day(),
        end_day: close.day(),
        findings,
        public_summary,
    })
}

fn push_default(
    findings: &mut Vec<Finding>,
    world: &RegionalEconomy,
    index: usize,
    event_id: u64,
    day: u64,
    borrower: AccountId,
    recovery: bool,
) {
    let is_missed = |event: &&crate::regional::Event| {
        if recovery {
            matches!(
                event.kind,
                Kind::RecoveryInstallment {
                    borrower: id,
                    paid: false,
                    ..
                } if id == borrower
            )
        } else {
            matches!(event.kind, Kind::Installment { paid: false, .. })
        }
    };
    let mut misses: Vec<_> = world.events()[..index]
        .iter()
        .filter(is_missed)
        .rev()
        .take(2)
        .collect();
    // The current installment event is emitted immediately after its default
    // marker; include it when checking the two-miss rule.
    if misses.len() < 2 {
        if let Some(next) = world.events().get(index + 1) {
            let current_miss = if recovery {
                matches!(
                    next.kind,
                    Kind::RecoveryInstallment {
                        borrower: id,
                        paid: false,
                        ..
                    } if id == borrower
                )
            } else {
                matches!(next.kind, Kind::Installment { paid: false, .. })
            };
            if current_miss {
                misses.push(next);
            }
        }
    }
    let opened = world.events()[..index].iter().rev().find(|event| {
        if recovery {
            matches!(
                event.kind,
                Kind::RecoveryOpened {
                    borrower: id,
                    ..
                } if id == borrower
            )
        } else {
            matches!(event.kind, Kind::LoanOpened { .. })
        }
    });
    let enough = misses.len() == 2;
    let mut evidence: Vec<_> = misses
        .iter()
        .map(|event| ref_for(event.id, event.day, None))
        .collect();
    if let Some(event) = opened {
        evidence.push(ref_for(event.id, event.day, None));
    }
    evidence.push(ref_for(event_id, day, None));
    findings.push(Finding {
        day,
        outcome: Outcome::LoanDefault { borrower },
        explanation: if enough {
            Explanation::DefaultAfterTwoRecordedMisses
        } else {
            Explanation::DefaultWithoutTwoRecordedMisses
        },
        evidence,
        missing: if enough {
            Vec::new()
        } else {
            vec![MissingDependency::TwoMissedInstallments]
        },
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional::{Config, Input, SERVICES};

    #[test]
    fn affordability_and_stockout_are_separate_observations() {
        let opening = RegionalEconomy::with_observability(Config {
            household_cash: [0, 100, 100],
            ..Config::default()
        })
        .unwrap();
        let mut poor = opening.clone();
        poor.apply(Input::Advance(1)).unwrap();
        let poor_trace = trace(&opening, &poor).unwrap();
        println!(
            "E11_DEBUG poor_events={:?} findings={:?}",
            poor.events()
                .iter()
                .filter(|e| matches!(
                    e.kind,
                    Kind::FoodShortfall { .. }
                        | Kind::RetailTurn { .. }
                        | Kind::Trade {
                            purpose: Purpose::Retail,
                            ..
                        }
                ))
                .collect::<Vec<_>>(),
            poor_trace.findings
        );
        assert!(poor_trace.findings.iter().any(|finding| {
            matches!(
                finding.outcome,
                Outcome::FoodShortfall { household, .. } if household == HOUSEHOLDS[0]
            ) && finding.explanation == Explanation::RetailInsufficientFundsObserved
        }));

        let opening = RegionalEconomy::with_observability(Config::default()).unwrap();
        let mut empty = opening.clone();
        empty.apply(Input::SupplyCapacity(0)).unwrap();
        empty.apply(Input::Advance(1)).unwrap();
        let empty_trace = trace(&opening, &empty).unwrap();
        assert!(empty_trace.findings.iter().any(|finding| {
            matches!(finding.outcome, Outcome::FoodShortfall { .. })
                && finding.explanation == Explanation::RetailInsufficientStockObserved
        }));
        println!(
            "E11_TRACE food_affordability={:?} food_stockout={:?}",
            poor_trace.public_summary, empty_trace.public_summary
        );
    }

    #[test]
    fn business_cash_bill_default_and_provider_traces() {
        let opening = RegionalEconomy::with_observability(Config {
            service_cash: 0,
            ..Config::default()
        })
        .unwrap();
        let mut business = opening.clone();
        business.apply(Input::CreditAccess(false)).unwrap();
        business.apply(Input::Advance(1)).unwrap();
        let business_trace = trace(&opening, &business).unwrap();
        assert!(business_trace.findings.iter().any(|finding| {
            finding.outcome == Outcome::BusinessOfferUnfunded { firm: SERVICES }
                && finding.explanation == Explanation::OperatingCashBelowSlotCost
        }));

        let opening = RegionalEconomy::with_observability(Config {
            regional_cash: 1500,
            ..Config::default()
        })
        .unwrap();
        let mut distressed = opening.clone();
        distressed.apply(Input::Advance(365)).unwrap();
        let distress_trace = trace(&opening, &distressed).unwrap();
        println!("E11_DEBUG distress_debt={:?} service_credit={:?} default_events={:?} misses={:?} findings={:?}", distressed.service_debt(), distressed.service_credit(), distressed.events().iter().filter(|e| matches!(e.kind, Kind::RecoveryDefault { .. })).collect::<Vec<_>>(), distressed.events().iter().filter(|e| matches!(e.kind, Kind::RecoveryInstallment { paid: false, .. })).take(3).collect::<Vec<_>>(), distress_trace.findings);
        assert!(distress_trace.findings.iter().any(|finding| {
            matches!(finding.outcome, Outcome::LoanDefault { borrower } if borrower == SERVICES)
                && finding.explanation == Explanation::DefaultAfterTwoRecordedMisses
        }));
        assert!(distress_trace.findings.iter().any(|finding| {
            matches!(finding.outcome, Outcome::ProviderOrderShortfall { .. })
                && finding.explanation == Explanation::ProviderShortfallCauseUnresolved
        }));
        assert!(distress_trace.findings.iter().any(|finding| {
            matches!(finding.outcome, Outcome::UnpaidBill { .. })
                && finding.explanation == Explanation::BillArrearsUnpaidPortionNotRecorded
        }));
        assert_eq!(distress_trace, trace(&opening, &distressed).unwrap());
        let restored = RegionalEconomy::restore(&distressed.snapshot()).unwrap();
        assert_eq!(distressed, restored);
        println!("E11_TRACE distress={:?}", distress_trace.public_summary);
    }

    #[test]
    fn rejects_incompatible_windows_and_keeps_public_summary_aggregate() {
        let opening = RegionalEconomy::with_observability(Config::default()).unwrap();
        let mut close = opening.clone();
        close.apply(Input::Advance(3)).unwrap();
        let other = RegionalEconomy::new(Config::default()).unwrap();
        assert!(matches!(
            trace(&other, &close),
            Err(TraceError::InvalidWindow(_))
        ));
        let report = trace(&opening, &close).unwrap();
        assert_eq!(report.public_summary.food_shortfall_events, 0);
        assert_eq!(report.public_summary.loan_defaults, 0);
        println!("E11_TRACE empty={:?}", report.public_summary);
    }
}
