//! CJ02: explicitly supplied witness statements and reviewed documents.
use super::{IncidentId, Kind, Register};
use crate::physical::ParcelId;
use crate::social::ResidentId;
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 2048;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name(pub u64);
    };
}
id_type!(ObservationId);
id_type!(StatementId);
id_type!(DocumentId);

/// A claim may be incomplete or mistaken. It is never checked against truth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claim {
    Occurrence,
    Location(ParcelId),
    Category(Kind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uncertainty {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    pub id: ObservationId,
    pub incident: IncidentId,
    pub witness: ResidentId,
    pub tick: u64,
    pub claim: Claim,
    pub uncertainty: Uncertainty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Personal(ObservationId),
    Hearsay(StatementId),
    Unattributed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Statement {
    pub id: StatementId,
    pub incident: IncidentId,
    pub speaker: ResidentId,
    pub tick: u64,
    pub claim: Claim,
    pub uncertainty: Uncertainty,
    pub basis: Basis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    PropertyRecord,
    AdministrativeRecord,
    SuppliedDocument,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Document {
    pub id: DocumentId,
    pub incident: IncidentId,
    pub tick: u64,
    pub origin: Origin,
    pub claim: Claim,
}

/// Explicit review of a document's claim. It does not establish guilt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Review {
    pub document: DocumentId,
    pub reviewer: ResidentId,
    pub tick: u64,
    pub accepted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Observe(Observation),
    State(Statement),
    Submit(Document),
    Review(Review),
}

impl Event {
    fn tick(self) -> u64 {
        match self {
            Self::Observe(v) => v.tick,
            Self::State(v) => v.tick,
            Self::Submit(v) => v.tick,
            Self::Review(v) => v.tick,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Incident,
    Resident,
    Claim,
    Source,
    Duplicate,
    Time,
    Review,
    Capacity,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    register: Register,
    reviewers: BTreeSet<ResidentId>,
    observations: BTreeMap<ObservationId, Observation>,
    statements: BTreeMap<StatementId, Statement>,
    documents: BTreeMap<DocumentId, Document>,
    reviews: BTreeMap<DocumentId, Review>,
    history: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    register: Register,
    reviewers: BTreeSet<ResidentId>,
    history: Vec<Event>,
}

impl Evidence {
    pub(super) fn register(&self) -> &Register {
        &self.register
    }

    /// Freeze the incident register for this evidence batch. Review authority
    /// is explicitly supplied by the simulation.
    pub fn new(register: &Register, reviewers: BTreeSet<ResidentId>) -> Result<Self, Error> {
        if reviewers.len() > 256 || reviewers.iter().any(|&r| !register.has_resident(r)) {
            return Err(Error::Config);
        }
        Ok(Self {
            register: register.clone(),
            reviewers,
            observations: BTreeMap::new(),
            statements: BTreeMap::new(),
            documents: BTreeMap::new(),
            reviews: BTreeMap::new(),
            history: Vec::new(),
        })
    }

    fn claim(&self, incident: IncidentId, tick: u64, claim: Claim) -> Result<(), Error> {
        let record = self
            .register
            .records()
            .get(&incident)
            .ok_or(Error::Incident)?;
        if tick < record.candidate.tick {
            return Err(Error::Time);
        }
        if let Claim::Location(parcel) = claim {
            if !self.register.parcels().contains(&parcel) {
                return Err(Error::Claim);
            }
        }
        Ok(())
    }

    /// Inputs are explicit simulation observations, statements and documents.
    /// This layer does not infer who witnessed an incident.
    pub fn apply(&mut self, event: Event) -> Result<(), Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::Capacity);
        }
        if self.history.last().is_some_and(|e| e.tick() > event.tick()) {
            return Err(Error::Time);
        }
        match event {
            Event::Observe(o) => {
                self.claim(o.incident, o.tick, o.claim)?;
                if !self.register.has_resident(o.witness) {
                    return Err(Error::Resident);
                }
                if o.id.0 == 0 || self.observations.contains_key(&o.id) {
                    return Err(Error::Duplicate);
                }
                self.observations.insert(o.id, o);
            }
            Event::State(s) => {
                self.claim(s.incident, s.tick, s.claim)?;
                if !self.register.has_resident(s.speaker) {
                    return Err(Error::Resident);
                }
                if s.id.0 == 0 || self.statements.contains_key(&s.id) {
                    return Err(Error::Duplicate);
                }
                match s.basis {
                    Basis::Personal(id) => {
                        let o = self.observations.get(&id).ok_or(Error::Source)?;
                        if o.witness != s.speaker
                            || o.incident != s.incident
                            || o.claim != s.claim
                            || o.tick > s.tick
                        {
                            return Err(Error::Source);
                        }
                    }
                    Basis::Hearsay(id) => {
                        let prior = self.statements.get(&id).ok_or(Error::Source)?;
                        if prior.incident != s.incident
                            || prior.claim != s.claim
                            || prior.tick > s.tick
                        {
                            return Err(Error::Source);
                        }
                    }
                    Basis::Unattributed => {}
                }
                self.statements.insert(s.id, s);
            }
            Event::Submit(d) => {
                self.claim(d.incident, d.tick, d.claim)?;
                if d.id.0 == 0 || self.documents.contains_key(&d.id) {
                    return Err(Error::Duplicate);
                }
                self.documents.insert(d.id, d);
            }
            Event::Review(r) => {
                let document = self.documents.get(&r.document).ok_or(Error::Source)?;
                if !self.reviewers.contains(&r.reviewer) || self.reviews.contains_key(&r.document) {
                    return Err(Error::Review);
                }
                if r.tick < document.tick {
                    return Err(Error::Time);
                }
                self.reviews.insert(r.document, r);
            }
        }
        self.history.push(event);
        Ok(())
    }

    /// Only the resident's own observations and statements are returned.
    pub fn personal(&self, resident: ResidentId) -> (Vec<Observation>, Vec<Statement>) {
        (
            self.observations
                .values()
                .filter(|o| o.witness == resident)
                .copied()
                .collect(),
            self.statements
                .values()
                .filter(|s| s.speaker == resident)
                .copied()
                .collect(),
        )
    }

    /// Administrative review results remain separate from personal testimony.
    pub fn reviewed(&self, incident: IncidentId) -> Vec<(Document, Review)> {
        self.reviews
            .iter()
            .filter_map(|(id, r)| {
                let document = self.documents.get(id)?;
                (document.incident == incident).then_some((*document, *r))
            })
            .collect()
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            register: self.register.clone(),
            reviewers: self.reviewers.clone(),
            history: self.history.clone(),
        }
    }

    pub fn restore(snapshot: &Snapshot) -> Result<Self, Error> {
        if snapshot.version != 1 || snapshot.history.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let mut world = Self::new(&snapshot.register, snapshot.reviewers.clone())
            .map_err(|_| Error::Snapshot)?;
        for &event in &snapshot.history {
            world.apply(event).map_err(|_| Error::Snapshot)?;
        }
        if world.snapshot() != *snapshot {
            return Err(Error::Snapshot);
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::justice::{Action, Candidate, Property};
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, Topology};
    use crate::regional::Config;
    use crate::social::SocialWorld;

    fn fixture() -> (Evidence, Vec<ResidentId>) {
        let sites = Topology::fixture();
        let land = LandRegister::fixture();
        let buildings = BuildingRegister::fixture(&sites, &land);
        let social = SocialWorld::new(Config::default(), 0).unwrap();
        let residents = social.residents().to_vec();
        let ids: Vec<_> = residents.iter().map(|r| r.id).collect();
        let mut register = Register::new(&land, &buildings, &residents, &[], &[]).unwrap();
        register
            .record(Candidate {
                id: IncidentId(1),
                tick: 10,
                resident: ids[0],
                property: Property::Parcel(ParcelId(1)),
                kind: Kind::Damage,
                action: Action::Alter,
            })
            .unwrap();
        let evidence = Evidence::new(&register, BTreeSet::from([ids[2]])).unwrap();
        (evidence, ids)
    }

    #[test]
    fn sources_are_explicit_and_replayable() {
        let (mut evidence, ids) = fixture();
        let observation = Observation {
            id: ObservationId(1),
            incident: IncidentId(1),
            witness: ids[1],
            tick: 10,
            claim: Claim::Location(ParcelId(2)),
            uncertainty: Uncertainty::High,
        };
        evidence.apply(Event::Observe(observation)).unwrap();
        let statement = Statement {
            id: StatementId(1),
            incident: IncidentId(1),
            speaker: ids[1],
            tick: 11,
            claim: observation.claim,
            uncertainty: Uncertainty::High,
            basis: Basis::Personal(observation.id),
        };
        let before = evidence.clone();
        assert_eq!(
            evidence.apply(Event::State(Statement {
                speaker: ids[0],
                ..statement
            })),
            Err(Error::Source)
        );
        assert_eq!(evidence, before);
        evidence.apply(Event::State(statement)).unwrap();
        evidence
            .apply(Event::State(Statement {
                id: StatementId(2),
                speaker: ids[0],
                tick: 12,
                basis: Basis::Hearsay(statement.id),
                ..statement
            }))
            .unwrap();
        assert_eq!(evidence.personal(ids[0]).0.len(), 0);
        assert_eq!(evidence.personal(ids[0]).1.len(), 1);
        assert!(evidence.reviewed(IncidentId(1)).is_empty());
        assert_eq!(Evidence::restore(&evidence.snapshot()).unwrap(), evidence);
    }

    #[test]
    fn matched_evidence() {
        for uncertainty in [Uncertainty::Low, Uncertainty::Medium, Uncertainty::High] {
            for claim in [
                Claim::Occurrence,
                Claim::Location(ParcelId(1)),
                Claim::Category(Kind::Damage),
            ] {
                for accepted in [false, true] {
                    let (mut evidence, ids) = fixture();
                    let observation = Observation {
                        id: ObservationId(1),
                        incident: IncidentId(1),
                        witness: ids[1],
                        tick: 10,
                        claim,
                        uncertainty,
                    };
                    evidence.apply(Event::Observe(observation)).unwrap();
                    evidence
                        .apply(Event::State(Statement {
                            id: StatementId(1),
                            incident: IncidentId(1),
                            speaker: ids[1],
                            tick: 11,
                            claim,
                            uncertainty,
                            basis: Basis::Personal(observation.id),
                        }))
                        .unwrap();
                    let document = Document {
                        id: DocumentId(1),
                        incident: IncidentId(1),
                        tick: 12,
                        origin: Origin::SuppliedDocument,
                        claim,
                    };
                    evidence.apply(Event::Submit(document)).unwrap();
                    let review = Review {
                        document: document.id,
                        reviewer: ids[2],
                        tick: 13,
                        accepted,
                    };
                    evidence.apply(Event::Review(review)).unwrap();
                    assert_eq!(evidence.reviewed(IncidentId(1)), vec![(document, review)]);
                    assert_eq!(Evidence::restore(&evidence.snapshot()).unwrap(), evidence);
                    println!("CJ02_ROW uncertainty={uncertainty:?} claim={claim:?} accepted={accepted} replay_equal=true");
                }
            }
        }
    }
}
