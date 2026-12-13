//! E07 private, read-only cash-flow diagnostics for the unchanged E05 model.
use crate::circulation::{HOUSEHOLDS, PRODUCER, REGION};
use crate::economy::{AccountId, Reject, RESIDENT, SHOP};
use crate::regional::{Kind, Purpose, RegionalEconomy, LANDLORD, LENDER, SERVICES, UTILITY};

pub const ACCOUNTS: [AccountId; 11] = [
    RESIDENT,
    SHOP,
    PRODUCER,
    REGION,
    SERVICES,
    LANDLORD,
    UTILITY,
    LENDER,
    HOUSEHOLDS[0],
    HOUSEHOLDS[1],
    HOUSEHOLDS[2],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditError {
    IncompatibleEndpoints,
    ReceiptMismatch,
    AccountMismatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountFlow {
    pub account: AccountId,
    pub opening: u64,
    pub closing: u64,
    pub received: u128,
    pub spent: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Audit {
    pub start_day: u64,
    pub end_day: u64,
    pub accounts: Vec<AccountFlow>,
    /// Gross committed cash by exact trade purpose, not net income.
    pub purposes: Vec<(Purpose, u128)>,
    /// Rejected attempts by reason, with no financial amount attributed.
    pub rejections: Vec<(Reject, u64)>,
    pub committed: usize,
    pub food_servings: u64,
    pub unmet_food: u64,
    pub jobless_worker_days: u64,
}

/// Compare checkpoints on a single observed trajectory. No state mutation,
/// no extrapolation, and no assumption that an observed flow caused an outcome.
pub fn audit(open: &RegionalEconomy, close: &RegionalEconomy) -> Result<Audit, AuditError> {
    let old = open.economy().journal();
    let new = close.economy().journal();
    if open.config() != close.config()
        || open.recirculation_enabled() != close.recirculation_enabled()
        || open.allocation() != close.allocation()
        || open.recovery_enabled() != close.recovery_enabled()
        || open.observability_enabled() != close.observability_enabled()
        || open.day() > close.day()
        || !open.balanced()
        || !close.balanced()
        || !close.events().starts_with(open.events())
        || !new.starts_with(old)
    {
        return Err(AuditError::IncompatibleEndpoints);
    }
    let mut accounts = ACCOUNTS
        .iter()
        .map(|&account| {
            Ok(AccountFlow {
                account,
                opening: open
                    .economy()
                    .cash(account)
                    .ok_or(AuditError::AccountMismatch)?,
                closing: close
                    .economy()
                    .cash(account)
                    .ok_or(AuditError::AccountMismatch)?,
                received: 0,
                spent: 0,
            })
        })
        .collect::<Result<Vec<_>, AuditError>>()?;
    let mut purposes: Vec<(Purpose, u128)> = Vec::new();
    let mut rejections: Vec<(Reject, u64)> = Vec::new();
    let mut receipts = new[old.len()..].iter();
    for event in &close.events()[open.events().len()..] {
        if let Kind::Trade {
            purpose,
            action,
            result,
        } = event.kind
        {
            match result {
                Ok(id) => {
                    let r = receipts.next().ok_or(AuditError::ReceiptMismatch)?;
                    if r.command.id != id || r.command.action != action || r.tick != event.day {
                        return Err(AuditError::ReceiptMismatch);
                    }
                    let amount = u128::from(r.amount);
                    accounts
                        .iter_mut()
                        .find(|a| a.account == r.debit)
                        .ok_or(AuditError::AccountMismatch)?
                        .spent += amount;
                    accounts
                        .iter_mut()
                        .find(|a| a.account == r.credit)
                        .ok_or(AuditError::AccountMismatch)?
                        .received += amount;
                    if let Some(p) = purposes.iter_mut().find(|p| p.0 == purpose) {
                        p.1 += amount;
                    } else {
                        purposes.push((purpose, amount));
                    }
                }
                Err(reason) => {
                    if let Some(p) = rejections.iter_mut().find(|p| p.0 == reason) {
                        p.1 += 1;
                    } else {
                        rejections.push((reason, 1));
                    }
                }
            }
        }
    }
    if receipts.next().is_some() {
        return Err(AuditError::ReceiptMismatch);
    }
    if accounts
        .iter()
        .any(|a| u128::from(a.opening) + a.received != u128::from(a.closing) + a.spent)
    {
        return Err(AuditError::AccountMismatch);
    }
    let before = open.household_stats();
    let after = close.household_stats();
    let mut food_servings = 0;
    let mut unmet_food = 0;
    for (a, b) in before.iter().zip(after.iter()) {
        food_servings += b
            .food_servings
            .checked_sub(a.food_servings)
            .ok_or(AuditError::IncompatibleEndpoints)?;
        unmet_food += b
            .unmet_food
            .checked_sub(a.unmet_food)
            .ok_or(AuditError::IncompatibleEndpoints)?;
    }
    Ok(Audit {
        start_day: open.day(),
        end_day: close.day(),
        accounts,
        purposes,
        rejections,
        committed: new.len() - old.len(),
        food_servings,
        unmet_food,
        jobless_worker_days: close
            .stats()
            .jobless_days
            .checked_sub(open.stats().jobless_days)
            .ok_or(AuditError::IncompatibleEndpoints)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional::{Config, Input};

    #[test]
    fn annual_reserve_comparison_and_reconciliation() {
        let mut reports = Vec::new();
        for regional_cash in [20_000, 1_500] {
            let opening = RegionalEconomy::new(Config {
                regional_cash,
                ..Config::default()
            })
            .unwrap();
            let mut closing = opening.clone();
            closing.apply(Input::Advance(365)).unwrap();
            let report = audit(&opening, &closing).unwrap();
            assert_eq!(report.accounts.len(), 11);
            assert_eq!(report.food_servings + report.unmet_food, 365 * 6);
            let gross: u128 = report.purposes.iter().map(|p| p.1).sum();
            assert_eq!(gross, report.accounts.iter().map(|a| a.spent).sum::<u128>());
            assert_eq!(
                gross,
                report.accounts.iter().map(|a| a.received).sum::<u128>()
            );
            let restored = RegionalEconomy::restore(&closing.snapshot()).unwrap();
            assert_eq!(audit(&opening, &restored).unwrap(), report);
            println!("E07_RESERVE={regional_cash} {report:?}");
            reports.push(report);
        }
        assert!(reports[0].food_servings > reports[1].food_servings);
        let region = |r: &Audit| {
            r.accounts
                .iter()
                .find(|a| a.account == REGION)
                .unwrap()
                .closing
        };
        assert!(region(&reports[1]) < region(&reports[0]));
    }

    #[test]
    fn subwindow_rejections_and_unrelated_checkpoint() {
        let mut open = RegionalEconomy::new(Config::default()).unwrap();
        open.apply(Input::SupplyCapacity(0)).unwrap();
        open.apply(Input::Advance(30)).unwrap();
        let mut close = open.clone();
        close
            .apply(Input::PlayerOrder {
                commodity: crate::economy::MILK,
                quantity: 3,
            })
            .unwrap();
        close.apply(Input::Advance(1)).unwrap();
        let report = audit(&open, &close).unwrap();
        assert_eq!(report.start_day, 30);
        assert_eq!(report.end_day, 31);
        assert_eq!(report.food_servings + report.unmet_food, 6);
        assert!(!report.rejections.is_empty());
        assert_eq!(
            report.committed,
            close.economy().journal().len() - open.economy().journal().len()
        );
        assert_eq!(audit(&close, &open), Err(AuditError::IncompatibleEndpoints));
        let other = RegionalEconomy::new(Config {
            regional_cash: 1,
            ..Config::default()
        })
        .unwrap();
        assert!(audit(&other, &close).is_err());
    }
}
