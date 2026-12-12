//! C05 read-only public projection and privileged causal inspection.
use crate::supply::{Event, Kind};
use std::collections::BTreeSet;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicFact {
    MarketBulletin { wholesale: u64, lead_hours: u64 },
    PostedQuote { unit_price: u64 },
    ShelfNotice { available: bool },
    DeliveryAnnouncement { quantity: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    pub evidence_id: u64,
    pub observed_at: u64,
    pub fact: PublicFact,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outlet {
    LocalRadio,
    MarketBulletin,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub outlet: Outlet,
    pub published_at: u64,
    pub evidence: Observation,
}
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let outlet = match self.outlet {
            Outlet::LocalRadio => "local-radio",
            Outlet::MarketBulletin => "market-bulletin",
        };
        write!(
            f,
            "outlet={outlet} published={} evidence={} observed={} ",
            self.published_at, self.evidence.evidence_id, self.evidence.observed_at
        )?;
        match self.evidence.fact {
            PublicFact::MarketBulletin { wholesale, lead_hours } => write!(f, "Regional market bulletin: wholesale milk quote {wholesale}; lead time for new orders {lead_hours} hours."),
            PublicFact::PostedQuote { unit_price } => write!(f, "Grocer posted milk quote: {unit_price} per unit."),
            PublicFact::ShelfNotice { available: true } => write!(f, "Grocer shelf notice: milk available at observation."),
            PublicFact::ShelfNotice { available: false } => write!(f, "Grocer shelf notice: milk out of stock at observation."),
            PublicFact::DeliveryAnnouncement { quantity } => write!(f, "Grocer announced arrival of {quantity} units of milk."),
        }
    }
}

/// Only explicitly public synthetic announcements are projected. Private causes,
/// receipts, orders, failed transactions and household accounts never enter this type.
pub fn observations(events: &[Event], as_of: u64) -> Vec<Observation> {
    events
        .iter()
        .filter(|e| e.tick <= as_of)
        .filter_map(|e| {
            let fact = match e.kind {
                Kind::Market { wholesale, delay } => PublicFact::MarketBulletin {
                    wholesale,
                    lead_hours: delay,
                },
                Kind::Quote(unit_price) => PublicFact::PostedQuote { unit_price },
                Kind::ShelfNotice { available } => PublicFact::ShelfNotice { available },
                Kind::Delivery { quantity, .. } => PublicFact::DeliveryAnnouncement { quantity },
                _ => return None,
            };
            Some(Observation {
                evidence_id: e.id,
                observed_at: e.tick,
                fact,
            })
        })
        .collect()
}

/// Deterministic outlet-specific selection from public observations alone.
pub fn reports(public: &[Observation], outlet: Outlet, as_of: u64) -> Vec<Report> {
    public
        .iter()
        .filter(|o| o.observed_at <= as_of)
        .filter(|o| match outlet {
            Outlet::LocalRadio => matches!(
                o.fact,
                PublicFact::ShelfNotice { .. } | PublicFact::DeliveryAnnouncement { .. }
            ),
            Outlet::MarketBulletin => matches!(
                o.fact,
                PublicFact::MarketBulletin { .. } | PublicFact::PostedQuote { .. }
            ),
        })
        .map(|&evidence| Report {
            outlet,
            published_at: as_of,
            evidence,
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectError {
    InvalidJournal,
    UnknownEvent,
}
impl fmt::Display for InspectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for InspectError {}

/// Privileged debug-only inspector. Validates contiguous IDs, monotone ticks,
/// and backward references before traversing the modeled dependency graph.
pub fn inspect(events: &[Event], root: u64) -> Result<Vec<Event>, InspectError> {
    for (i, event) in events.iter().enumerate() {
        if event.id != i as u64 + 1
            || (i > 0 && events[i - 1].tick > event.tick)
            || event
                .causes
                .iter()
                .flatten()
                .any(|&id| id == 0 || id >= event.id)
        {
            return Err(InspectError::InvalidJournal);
        }
    }
    if root == 0 || root > events.len() as u64 {
        return Err(InspectError::UnknownEvent);
    }
    let mut seen = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(id) = pending.pop() {
        if seen.insert(id) {
            pending.extend(events[id as usize - 1].causes.iter().flatten().copied());
        }
    }
    Ok(seen.into_iter().map(|id| events[id as usize - 1]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hamlet::{Config, Hamlet, Input};

    fn fixture(shock: bool) -> Hamlet {
        let mut h = Hamlet::new(Config::default()).unwrap();
        if shock {
            h.apply(Input::Market {
                wholesale: 6,
                delay: 20,
            })
            .unwrap();
        }
        h.apply(Input::Advance(24)).unwrap();
        h
    }

    #[test]
    fn public_evidence_and_editorial_boundaries() {
        let h = fixture(true);
        let public = observations(h.events(), h.tick());
        for outlet in [Outlet::LocalRadio, Outlet::MarketBulletin] {
            for report in reports(&public, outlet, h.tick()) {
                let evidence = h.events()[(report.evidence.evidence_id - 1) as usize];
                assert_eq!(observations(&[evidence], h.tick()), vec![report.evidence]);
                assert!(matches!(
                    evidence.kind,
                    Kind::Market { .. }
                        | Kind::Quote(_)
                        | Kind::ShelfNotice { .. }
                        | Kind::Delivery { .. }
                ));
                let text = report.to_string();
                assert!(
                    !text.contains("AccountId")
                        && !text.contains("CommandId")
                        && !text.contains("receipt")
                );
            }
        }
        assert!(reports(&public, Outlet::LocalRadio, h.tick())
            .iter()
            .all(|r| matches!(
                r.evidence.fact,
                PublicFact::ShelfNotice { .. } | PublicFact::DeliveryAnnouncement { .. }
            )));
        assert!(reports(&public, Outlet::MarketBulletin, h.tick())
            .iter()
            .all(|r| matches!(
                r.evidence.fact,
                PublicFact::MarketBulletin { .. } | PublicFact::PostedQuote { .. }
            )));
    }

    #[test]
    fn shock_news_and_time_boundary() {
        let normal = fixture(false);
        let shock = fixture(true);
        let p = observations(shock.events(), 12);
        assert!(p.windows(2).all(|w| w[0].observed_at <= w[1].observed_at));
        assert!(p.iter().all(|o| o.observed_at <= 12));
        assert!(p
            .iter()
            .any(|o| matches!(o.fact, PublicFact::ShelfNotice { available: false })));
        assert!(!observations(normal.events(), 12)
            .iter()
            .any(|o| matches!(o.fact, PublicFact::ShelfNotice { available: false })));
        assert!(p.iter().any(|o| matches!(
            o.fact,
            PublicFact::MarketBulletin {
                wholesale: 6,
                lead_hours: 20
            }
        )));
        assert!(!p
            .iter()
            .any(|o| matches!(o.fact, PublicFact::DeliveryAnnouncement { .. })));
        let later = observations(shock.events(), 24);
        assert!(later
            .iter()
            .any(|o| matches!(o.fact, PublicFact::DeliveryAnnouncement { quantity: 5 })));
        assert!(reports(&later, Outlet::LocalRadio, 12)
            .iter()
            .all(|r| r.evidence.observed_at <= 12));
    }

    #[test]
    fn privileged_cause_chain_and_invalid_refs() {
        let h = fixture(true);
        let delivery = h
            .events()
            .iter()
            .find(|e| matches!(e.kind, Kind::Delivery { .. }))
            .unwrap();
        let chain = inspect(h.events(), delivery.id).unwrap();
        assert!(chain.iter().any(|e| matches!(e.kind, Kind::Order { .. })));
        assert!(chain.iter().any(|e| matches!(e.kind, Kind::Market { .. })));
        assert_eq!(chain.last(), Some(delivery));
        let mut bad = h.events().to_vec();
        bad[0].causes[0] = Some(1);
        assert_eq!(
            inspect(&bad, delivery.id),
            Err(InspectError::InvalidJournal)
        );
        assert_eq!(inspect(h.events(), 0), Err(InspectError::UnknownEvent));
    }

    #[test]
    fn reports_replay_identically_and_do_not_mutate() {
        let mut a = Hamlet::new(Config::default()).unwrap();
        a.apply(Input::Market {
            wholesale: 6,
            delay: 20,
        })
        .unwrap();
        a.apply(Input::Advance(12)).unwrap();
        let mut b = Hamlet::restore(&a.snapshot()).unwrap();
        for h in [&mut a, &mut b] {
            h.apply(Input::Advance(12)).unwrap();
        }
        let before = a.snapshot();
        let report = |h: &Hamlet| {
            reports(
                &observations(h.events(), h.tick()),
                Outlet::LocalRadio,
                h.tick(),
            )
        };
        assert_eq!(report(&a), report(&b));
        assert_eq!(a.snapshot(), before);
        assert_eq!(a.events(), b.events());
        let mut old = before;
        old[7] = b'4';
        assert!(Hamlet::restore(&old).is_err());
    }
}
