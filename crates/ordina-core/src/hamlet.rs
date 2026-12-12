//! C04 bounded autonomous fixture. All cash and goods share C02/C03 authority.
use crate::{
    economy::*,
    supply::{Event, Genesis, Input as SupplyInput, Supply},
};

pub const EMPLOYER: AccountId = AccountId(4);
const MAGIC: &[u8; 8] = b"ORDH0005";
pub const MAX_HOURS: u64 = 8760;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub seed: u64,
    pub households: u64,
    pub household_cash: u64,
    pub employer_cash: u64,
    pub supplier_stock: u64,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            seed: 42,
            households: 3,
            household_cash: 10,
            employer_cash: 300,
            supplier_stock: 60,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Advance(u64),
    Market { wholesale: u64, delay: u64 },
    PlayerBuy(u64),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hamlet {
    config: Config,
    supply: Supply,
    consumed: u128,
    last_available: bool,
    initial_cash: u128,
    initial_milk: u128,
    inputs: Vec<Input>,
}
impl Hamlet {
    pub fn new(config: Config) -> Result<Self, Reject> {
        if !(1..=8).contains(&config.households) {
            return Err(Reject::InvalidSnapshot);
        }
        let mut extra = vec![(EMPLOYER, config.employer_cash, 0)];
        for i in 0..config.households {
            extra.push((AccountId(10 + i), config.household_cash, 0));
        }
        let mut supply = Supply::with_accounts(
            config.seed,
            Genesis {
                supplier_stock: config.supplier_stock,
                ..Genesis::default()
            },
            &extra,
        );
        let last_available = supply.publish_availability(None);
        let initial_cash = supply.economy().total_cash();
        let initial_milk = supply.economy().total_stock(MILK);
        Ok(Self {
            config,
            supply,
            consumed: 0,
            last_available,
            initial_cash,
            initial_milk,
            inputs: Vec::new(),
        })
    }
    pub fn tick(&self) -> u64 {
        self.supply.tick()
    }
    pub fn economy(&self) -> &Economy {
        self.supply.economy()
    }
    pub fn events(&self) -> &[Event] {
        self.supply.events()
    }
    pub fn pending_due(&self) -> Option<u64> {
        self.supply.pending_due()
    }
    pub fn quote(&self) -> u64 {
        self.supply.quote()
    }
    pub fn consumed(&self) -> u128 {
        self.consumed
    }
    pub fn balanced(&self) -> bool {
        self.economy().total_cash() == self.initial_cash
            && self.economy().total_stock(MILK) + self.consumed == self.initial_milk
    }
    fn hour(&mut self) -> Result<(), Reject> {
        // 1. Arrival, 2. wages/expenses, 3. household buying, 4. consumption, 5. shop order.
        self.supply.apply(SupplyInput::Advance(1))?;
        let hour = self.tick() % 24;
        for i in 0..self.config.households {
            let id = AccountId(10 + i);
            if hour == 7 {
                self.supply.cash_flow(EMPLOYER, id, 8);
                self.supply.cash_flow(id, EMPLOYER, 2);
            }
        }
        for i in 0..self.config.households {
            let id = AccountId(10 + i);
            let shopping_hour = 8 + (i + self.config.seed % 8) % 8;
            if hour == shopping_hour && self.economy().stock(id, MILK) == Some(0) {
                self.supply.household_buy(id);
            }
        }
        if hour == 19 {
            for i in 0..self.config.households {
                if self.supply.consume(AccountId(10 + i)) {
                    self.consumed += 1;
                }
            }
        }
        if self.supply.pending_due().is_none() && self.economy().stock(SHOP, MILK).unwrap() <= 2 {
            let qty = self.supply.affordable_order(6);
            if qty > 0 {
                self.supply.apply(SupplyInput::Order(qty))?;
            }
        }
        self.last_available = self.supply.publish_availability(Some(self.last_available));
        debug_assert!(self.balanced());
        self.inputs.push(Input::Advance(1));
        Ok(())
    }
    pub fn apply(&mut self, input: Input) -> Result<(), Reject> {
        match input {
            Input::Advance(hours) => {
                if self
                    .tick()
                    .checked_add(hours)
                    .is_none_or(|end| end > MAX_HOURS)
                {
                    return Err(Reject::Overflow);
                }
                for _ in 0..hours {
                    self.hour()?;
                }
                return Ok(());
            }
            Input::Market { wholesale, delay } => self
                .supply
                .apply(SupplyInput::Market { wholesale, delay })?,
            Input::PlayerBuy(qty) => {
                self.supply.apply(SupplyInput::Buy(qty))?;
                self.last_available = self.supply.publish_availability(Some(self.last_available));
            }
        }
        self.inputs.push(input);
        Ok(())
    }
    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for v in [
            self.config.seed,
            self.config.households,
            self.config.household_cash,
            self.config.employer_cash,
            self.config.supplier_stock,
            self.inputs.len() as u64,
        ] {
            bytes.extend(v.to_le_bytes());
        }
        for input in &self.inputs {
            let (tag, a, b) = match *input {
                Input::Advance(a) => (0, a, 0),
                Input::Market { wholesale, delay } => (1, wholesale, delay),
                Input::PlayerBuy(a) => (2, a, 0),
            };
            for v in [tag, a, b] {
                bytes.extend(v.to_le_bytes());
            }
        }
        bytes
    }
    pub fn restore(bytes: &[u8]) -> Result<Self, Reject> {
        if bytes.len() < 56 || &bytes[..8] != MAGIC {
            return Err(Reject::InvalidSnapshot);
        }
        let mut v = [0u64; 6];
        for (dst, src) in v.iter_mut().zip(bytes[8..56].as_chunks::<8>().0) {
            *dst = u64::from_le_bytes(*src);
        }
        let [seed, households, household_cash, employer_cash, supplier_stock, count] = v;
        let (records, rest) = bytes[56..].as_chunks::<24>();
        if !rest.is_empty() || records.len() as u64 != count {
            return Err(Reject::InvalidSnapshot);
        }
        let mut h = Self::new(Config {
            seed,
            households,
            household_cash,
            employer_cash,
            supplier_stock,
        })?;
        for record in records {
            let mut v = [0u64; 3];
            for (dst, src) in v.iter_mut().zip(record.as_chunks::<8>().0) {
                *dst = u64::from_le_bytes(*src);
            }
            let input = match v {
                [0, 1, 0] => Input::Advance(1),
                [1, wholesale, delay] => Input::Market { wholesale, delay },
                [2, a, 0] => Input::PlayerBuy(a),
                _ => return Err(Reject::InvalidSnapshot),
            };
            h.apply(input).map_err(|_| Reject::InvalidSnapshot)?;
        }
        Ok(h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::supply::{Failure, Kind};

    #[test]
    fn idle_player_multiday_conservation() {
        let mut h = Hamlet::new(Config::default()).unwrap();
        for _ in 0..120 {
            h.apply(Input::Advance(1)).unwrap();
            assert!(h.balanced());
        }
        assert_eq!(h.economy().cash(RESIDENT), Some(100));
        assert_eq!(h.economy().stock(RESIDENT, MILK), Some(0));
        assert!(h.consumed() >= 9);
        assert!(h
            .events()
            .iter()
            .any(|e| matches!(e.kind, Kind::Delivery { .. })));
        assert!(h
            .events()
            .iter()
            .any(|e| matches!(e.kind, Kind::HouseholdPurchase { .. })));
    }
    #[test]
    fn shock_changes_autonomous_outcome() {
        let mut normal = Hamlet::new(Config::default()).unwrap();
        let mut shock = normal.clone();
        shock
            .apply(Input::Market {
                wholesale: 6,
                delay: 20,
            })
            .unwrap();
        for h in [&mut normal, &mut shock] {
            h.apply(Input::Advance(24)).unwrap();
            assert!(h.balanced());
        }
        assert_eq!(normal.consumed(), 3);
        assert_eq!(shock.consumed(), 1);
        assert!(shock.events().iter().any(|e| matches!(
            e.kind,
            Kind::HouseholdRejected {
                reason: Failure::Transaction(Reject::InsufficientStock),
                ..
            }
        )));
    }
    #[test]
    fn poor_households_and_finite_employer() {
        let mut h = Hamlet::new(Config {
            employer_cash: 0,
            household_cash: 0,
            ..Config::default()
        })
        .unwrap();
        h.apply(Input::Advance(48)).unwrap();
        assert_eq!(h.consumed(), 0);
        assert!(h.balanced());
        assert!(h.events().iter().any(|e| matches!(
            e.kind,
            Kind::CashFlow {
                result: Err(Reject::InsufficientFunds),
                ..
            }
        )));
        assert!(h.events().iter().any(|e| matches!(
            e.kind,
            Kind::HouseholdRejected {
                reason: Failure::Transaction(Reject::InsufficientFunds),
                ..
            }
        )));
    }
    #[test]
    fn save_resume_chunking_pending_and_player() {
        let mut a = Hamlet::new(Config::default()).unwrap();
        a.apply(Input::Advance(2)).unwrap();
        assert!(a.pending_due().is_some());
        let bytes = a.snapshot();
        assert!(Hamlet::restore(&bytes[..bytes.len() - 1]).is_err());
        let mut b = Hamlet::restore(&bytes).unwrap();
        a.apply(Input::Advance(8)).unwrap();
        for _ in 0..8 {
            b.apply(Input::Advance(1)).unwrap();
        }
        for h in [&mut a, &mut b] {
            h.apply(Input::PlayerBuy(1)).unwrap();
            h.apply(Input::Advance(62)).unwrap();
        }
        assert_eq!(a, b);
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(Hamlet::restore(&a.snapshot()).unwrap(), a);
        let before = a.clone();
        assert!(a.apply(Input::Advance(MAX_HOURS)).is_err());
        assert_eq!(a, before);
    }
    #[test]
    fn finite_supply_exhaustion_is_accounted() {
        let mut h = Hamlet::new(Config {
            supplier_stock: 1,
            ..Config::default()
        })
        .unwrap();
        h.apply(Input::Advance(120)).unwrap();
        assert_eq!(h.consumed(), 2);
        assert_eq!(h.economy().total_stock(MILK), 0);
        assert!(h.balanced());
    }
}
