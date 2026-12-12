//! C03 synthetic supply chain. Orders are explicit shop decisions; arrivals run on time.
use crate::{economy::*, Kernel};

pub const SUPPLIER: AccountId = AccountId(3);
const MAGIC: &[u8; 8] = b"ORDS0003";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Genesis {
    pub resident_cash: u64,
    pub shop_cash: u64,
    pub supplier_cash: u64,
    pub shop_stock: u64,
    pub supplier_stock: u64,
}
impl Default for Genesis {
    fn default() -> Self {
        Self {
            resident_cash: 100,
            shop_cash: 50,
            supplier_cash: 100,
            shop_stock: 1,
            supplier_stock: 30,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Advance(u64),
    Market { wholesale: u64, delay: u64 },
    Order(u64),
    Buy(u64),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Closed,
    PendingOrder,
    Transaction(Reject),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Market {
        wholesale: u64,
        delay: u64,
    },
    Quote(u64),
    ShelfNotice {
        available: bool,
    },
    Order {
        quantity: u64,
        due: u64,
        unit_price: u64,
    },
    Delivery {
        quantity: u64,
        receipt: CommandId,
    },
    Purchase {
        quantity: u64,
        receipt: CommandId,
    },
    Rejected {
        input: Input,
        reason: Failure,
    },
    DeliveryFailed {
        reason: Reject,
    },
    HouseholdPurchase {
        buyer: AccountId,
        quantity: u64,
        receipt: CommandId,
    },
    HouseholdRejected {
        buyer: AccountId,
        reason: Failure,
    },
    CashFlow {
        from: AccountId,
        to: AccountId,
        amount: u64,
        result: Result<CommandId, Reject>,
    },
    Consumption {
        account: AccountId,
        quantity: u64,
        result: Result<(), Reject>,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub id: u64,
    pub tick: u64,
    pub causes: [Option<u64>; 2],
    pub kind: Kind,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pending {
    quantity: u64,
    due: u64,
    unit_price: u64,
    event: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Supply {
    seed: u64,
    genesis: Genesis,
    clock: Kernel,
    economy: Economy,
    wholesale: u64,
    delay: u64,
    pending: Option<Pending>,
    market_event: Option<u64>,
    stock_event: Option<u64>,
    quote_event: u64,
    events: Vec<Event>,
    inputs: Vec<Input>,
}
impl Supply {
    pub fn new(seed: u64, genesis: Genesis) -> Self {
        Self::with_accounts(seed, genesis, &[])
    }
    pub(crate) fn with_accounts(
        seed: u64,
        genesis: Genesis,
        extra: &[(AccountId, u64, u64)],
    ) -> Self {
        let mut accounts = vec![
            (RESIDENT, genesis.resident_cash, 0),
            (SHOP, genesis.shop_cash, genesis.shop_stock),
            (SUPPLIER, genesis.supplier_cash, genesis.supplier_stock),
        ];
        accounts.extend_from_slice(extra);
        let mut s = Self {
            seed,
            genesis,
            clock: Kernel::new(seed),
            economy: Economy::genesis(&accounts),
            wholesale: 3,
            delay: 4,
            pending: None,
            market_event: None,
            stock_event: None,
            quote_event: 0,
            events: Vec::new(),
            inputs: Vec::new(),
        };
        s.quote_event = s.emit(Kind::Quote(s.quote()), [None, None]);
        s
    }
    pub fn tick(&self) -> u64 {
        self.clock.tick()
    }
    pub fn economy(&self) -> &Economy {
        &self.economy
    }
    pub fn events(&self) -> &[Event] {
        &self.events
    }
    pub fn is_open(&self) -> bool {
        (8..18).contains(&(self.tick() % 24))
    }
    pub fn quote(&self) -> u64 {
        self.wholesale
            + 2
            + if self.economy.stock(SHOP, MILK).unwrap() <= 2 {
                2
            } else {
                0
            }
    }
    pub fn pending_due(&self) -> Option<u64> {
        self.pending.map(|p| p.due)
    }
    fn emit(&mut self, kind: Kind, causes: [Option<u64>; 2]) -> u64 {
        let id = self.events.len() as u64 + 1;
        self.events.push(Event {
            id,
            tick: self.tick(),
            causes,
            kind,
        });
        id
    }
    fn update_quote(&mut self, before: u64) {
        if self.quote() != before {
            self.quote_event = self.emit(
                Kind::Quote(self.quote()),
                [self.market_event, self.stock_event],
            );
        }
    }
    fn trade(
        &mut self,
        buyer: AccountId,
        seller: AccountId,
        quantity: u64,
        unit_price: u64,
    ) -> Result<CommandId, Reject> {
        let id = CommandId(self.economy.journal().len() as u64 + 1);
        self.economy.apply(
            self.tick(),
            Command {
                id,
                action: Action::Purchase {
                    buyer,
                    seller,
                    commodity: MILK,
                    quantity,
                    unit_price,
                },
            },
        )?;
        Ok(id)
    }
    fn reject(&mut self, input: Input, reason: Failure, causes: [Option<u64>; 2]) {
        self.emit(Kind::Rejected { input, reason }, causes);
    }
    fn arrive(&mut self, p: Pending) {
        let before = self.quote();
        match self.trade(SHOP, SUPPLIER, p.quantity, p.unit_price) {
            Ok(receipt) => {
                self.stock_event = Some(self.emit(
                    Kind::Delivery {
                        quantity: p.quantity,
                        receipt,
                    },
                    [Some(p.event), None],
                ));
                self.update_quote(before);
            }
            Err(reason) => {
                self.emit(Kind::DeliveryFailed { reason }, [Some(p.event), None]);
            }
        }
    }
    // Synthetic public shelf notice, not a disclosure of a customer's transaction.
    pub(crate) fn publish_availability(&mut self, previous: Option<bool>) -> bool {
        let available = self.economy.stock(SHOP, MILK).unwrap() > 0;
        if previous != Some(available) {
            self.emit(Kind::ShelfNotice { available }, [self.stock_event, None]);
        }
        available
    }
    pub(crate) fn household_buy(&mut self, buyer: AccountId) {
        let causes = [Some(self.quote_event), self.stock_event];
        let before = self.quote();
        let result = if self.is_open() {
            self.trade(buyer, SHOP, 1, before)
                .map_err(Failure::Transaction)
        } else {
            Err(Failure::Closed)
        };
        match result {
            Ok(receipt) => {
                self.stock_event = Some(self.emit(
                    Kind::HouseholdPurchase {
                        buyer,
                        quantity: 1,
                        receipt,
                    },
                    causes,
                ));
                self.update_quote(before);
            }
            Err(reason) => {
                self.emit(Kind::HouseholdRejected { buyer, reason }, causes);
            }
        }
    }
    pub(crate) fn cash_flow(&mut self, from: AccountId, to: AccountId, amount: u64) {
        let id = CommandId(self.economy.journal().len() as u64 + 1);
        let result = self
            .economy
            .apply(
                self.tick(),
                Command {
                    id,
                    action: Action::Transfer { from, to, amount },
                },
            )
            .map(|_| id);
        self.emit(
            Kind::CashFlow {
                from,
                to,
                amount,
                result,
            },
            [None, None],
        );
    }
    pub(crate) fn consume(&mut self, account: AccountId) -> bool {
        let result = self.economy.consume(account, 1);
        self.emit(
            Kind::Consumption {
                account,
                quantity: 1,
                result,
            },
            [None, None],
        );
        result.is_ok()
    }
    pub(crate) fn affordable_order(&self, target: u64) -> u64 {
        let stock = self.economy.stock(SHOP, MILK).unwrap();
        let available = self.economy.stock(SUPPLIER, MILK).unwrap();
        let affordable = self.economy.cash(SHOP).unwrap() / self.wholesale;
        target.saturating_sub(stock).min(available).min(affordable)
    }
    /// Inputs are ordered explicitly. A failed business action is an observable event,
    /// while invalid control inputs are rejected without changing any state.
    pub fn apply(&mut self, input: Input) -> Result<(), Reject> {
        match input {
            Input::Advance(hours) => {
                let end = self.tick().checked_add(hours).ok_or(Reject::Overflow)?;
                if let Some(p) = self.pending.filter(|p| p.due <= end) {
                    self.clock
                        .advance(p.due - self.tick())
                        .map_err(|_| Reject::Overflow)?;
                    self.pending = None;
                    self.arrive(p);
                }
                self.clock
                    .advance(end - self.tick())
                    .map_err(|_| Reject::Overflow)?;
            }
            Input::Market { wholesale, delay } => {
                if !(1..=1_000_000).contains(&wholesale) || !(1..=720).contains(&delay) {
                    return Err(Reject::InvalidSnapshot);
                }
                let before = self.quote();
                self.wholesale = wholesale;
                self.delay = delay;
                self.market_event =
                    Some(self.emit(Kind::Market { wholesale, delay }, [None, None]));
                self.update_quote(before);
            }
            Input::Order(quantity) => {
                if self.pending.is_some() {
                    self.reject(
                        input,
                        Failure::PendingOrder,
                        [self.pending.map(|p| p.event), None],
                    );
                } else if quantity == 0 {
                    self.reject(
                        input,
                        Failure::Transaction(Reject::ZeroAmount),
                        [None, None],
                    );
                } else {
                    let due = self
                        .tick()
                        .checked_add(self.delay)
                        .ok_or(Reject::Overflow)?;
                    let event = self.emit(
                        Kind::Order {
                            quantity,
                            due,
                            unit_price: self.wholesale,
                        },
                        [self.market_event, self.stock_event],
                    );
                    self.pending = Some(Pending {
                        quantity,
                        due,
                        unit_price: self.wholesale,
                        event,
                    });
                }
            }
            Input::Buy(quantity) => {
                let causes = [Some(self.quote_event), self.stock_event];
                if !self.is_open() {
                    self.reject(input, Failure::Closed, causes);
                } else {
                    let before = self.quote();
                    match self.trade(RESIDENT, SHOP, quantity, before) {
                        Ok(receipt) => {
                            self.stock_event =
                                Some(self.emit(Kind::Purchase { quantity, receipt }, causes));
                            self.update_quote(before);
                        }
                        Err(reason) => self.reject(input, Failure::Transaction(reason), causes),
                    }
                }
            }
        }
        self.inputs.push(input);
        Ok(())
    }
    /// Replay envelope: fixed genesis + ordered external inputs; derived state is rebuilt.
    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for v in [
            self.seed,
            self.genesis.resident_cash,
            self.genesis.shop_cash,
            self.genesis.supplier_cash,
            self.genesis.shop_stock,
            self.genesis.supplier_stock,
            self.inputs.len() as u64,
        ] {
            bytes.extend(v.to_le_bytes());
        }
        for input in &self.inputs {
            let (tag, a, b) = match *input {
                Input::Advance(a) => (0, a, 0),
                Input::Market { wholesale, delay } => (1, wholesale, delay),
                Input::Order(a) => (2, a, 0),
                Input::Buy(a) => (3, a, 0),
            };
            for v in [tag, a, b] {
                bytes.extend(v.to_le_bytes());
            }
        }
        bytes
    }
    pub fn restore(bytes: &[u8]) -> Result<Self, Reject> {
        if bytes.len() < 64 || &bytes[..8] != MAGIC {
            return Err(Reject::InvalidSnapshot);
        }
        let mut header = [0u64; 7];
        for (dst, src) in header.iter_mut().zip(bytes[8..64].as_chunks::<8>().0) {
            *dst = u64::from_le_bytes(*src);
        }
        let [seed, resident_cash, shop_cash, supplier_cash, shop_stock, supplier_stock, count] =
            header;
        let (records, rest) = bytes[64..].as_chunks::<24>();
        if !rest.is_empty() || records.len() as u64 != count {
            return Err(Reject::InvalidSnapshot);
        }
        let mut s = Self::new(
            seed,
            Genesis {
                resident_cash,
                shop_cash,
                supplier_cash,
                shop_stock,
                supplier_stock,
            },
        );
        for record in records {
            let [tag, a, b] = record.as_chunks::<8>().0 else {
                return Err(Reject::InvalidSnapshot);
            };
            let input = match (
                u64::from_le_bytes(*tag),
                u64::from_le_bytes(*a),
                u64::from_le_bytes(*b),
            ) {
                (0, a, 0) => Input::Advance(a),
                (1, wholesale, delay) => Input::Market { wholesale, delay },
                (2, a, 0) => Input::Order(a),
                (3, a, 0) => Input::Buy(a),
                _ => return Err(Reject::InvalidSnapshot),
            };
            s.apply(input).map_err(|_| Reject::InvalidSnapshot)?;
        }
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn apply(s: &mut Supply, inputs: &[Input]) {
        for &input in inputs {
            s.apply(input).unwrap();
        }
    }
    #[test]
    fn purchase_failures_and_authoritative_price() {
        let mut s = Supply::new(42, Genesis::default());
        apply(
            &mut s,
            &[
                Input::Buy(1),
                Input::Advance(8),
                Input::Buy(1),
                Input::Buy(1),
            ],
        );
        assert!(matches!(
            s.events()[1].kind,
            Kind::Rejected {
                reason: Failure::Closed,
                ..
            }
        ));
        assert_eq!(s.economy().cash(RESIDENT), Some(93));
        assert_eq!(s.economy().stock(SHOP, MILK), Some(0));
        assert!(matches!(
            s.events().last().unwrap().kind,
            Kind::Rejected {
                reason: Failure::Transaction(Reject::InsufficientStock),
                ..
            }
        ));
        let mut poor = Supply::new(
            42,
            Genesis {
                resident_cash: 1,
                ..Genesis::default()
            },
        );
        apply(&mut poor, &[Input::Advance(8), Input::Buy(1)]);
        assert!(matches!(
            poor.events().last().unwrap().kind,
            Kind::Rejected {
                reason: Failure::Transaction(Reject::InsufficientFunds),
                ..
            }
        ));
        assert_eq!(poor.economy().stock(SHOP, MILK), Some(1));
    }
    #[test]
    fn matched_shortage_and_recovery() {
        let mut normal = Supply::new(42, Genesis::default());
        let mut shock = normal.clone();
        apply(
            &mut shock,
            &[Input::Market {
                wholesale: 6,
                delay: 12,
            }],
        );
        for s in [&mut normal, &mut shock] {
            apply(
                s,
                &[
                    Input::Advance(8),
                    Input::Buy(1),
                    Input::Order(5),
                    Input::Advance(4),
                ],
            );
        }
        assert_eq!(normal.economy().stock(SHOP, MILK), Some(5));
        assert_eq!(shock.economy().stock(SHOP, MILK), Some(0));
        assert_eq!(normal.quote(), 5);
        assert_eq!(shock.quote(), 10);
        let resumed = Supply::restore(&shock.snapshot()).unwrap();
        assert_eq!(resumed, shock);
        apply(
            &mut shock,
            &[
                Input::Market {
                    wholesale: 3,
                    delay: 4,
                },
                Input::Advance(8),
            ],
        );
        assert_eq!(shock.economy().stock(SHOP, MILK), Some(5));
        assert_eq!(shock.quote(), 5);
        assert_eq!(shock.economy().total_cash(), 250);
        assert_eq!(shock.economy().total_stock(MILK), 31);
        assert_eq!(Supply::restore(&shock.snapshot()).unwrap(), shock);
        for e in shock.events() {
            assert!(e.causes.iter().flatten().all(|&id| id < e.id));
        }
    }
    #[test]
    fn failed_delivery_keeps_ledger_unchanged() {
        let mut s = Supply::new(
            0,
            Genesis {
                supplier_stock: 1,
                ..Genesis::default()
            },
        );
        apply(&mut s, &[Input::Order(2), Input::Advance(4)]);
        assert!(matches!(
            s.events().last().unwrap().kind,
            Kind::DeliveryFailed {
                reason: Reject::InsufficientStock
            }
        ));
        assert!(s.economy().journal().is_empty());
        assert_eq!(s.pending_due(), None);
        assert_eq!(s.economy().total_stock(MILK), 2);
    }
    #[test]
    fn invalid_control_and_truncated_snapshot() {
        let mut s = Supply::new(0, Genesis::default());
        let before = s.clone();
        assert!(s
            .apply(Input::Market {
                wholesale: 0,
                delay: 4
            })
            .is_err());
        assert_eq!(s, before);
        s.apply(Input::Order(1)).unwrap();
        let bytes = s.snapshot();
        assert!(Supply::restore(&bytes[..64]).is_err());
        assert!(Supply::restore(&bytes[..bytes.len() - 1]).is_err());
        let mut a = Supply::restore(&bytes).unwrap();
        apply(&mut a, &[Input::Advance(4)]);
        apply(&mut s, &[Input::Advance(4)]);
        assert_eq!(a, s);
    }
}
