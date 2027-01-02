//! One thing that happened, with its identity, its kind, its times, who took part and what moved.

use vimbai_contracts::identity::ContractId;

use crate::effects::EconomicEffect;
use crate::identity::EventId;
use crate::participants::{Participant, ParticipantRole};
use crate::registry::{EventTypeRegistry, Leg};
use crate::temporal::{KnowledgeTime, OccurrenceTime};
use crate::EventError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EconomicEvent {
    pub id: EventId,
    pub kind: String,
    pub occurred: OccurrenceTime,
    pub known: KnowledgeTime,
    pub participants: Vec<Participant>,
    pub effect: EconomicEffect,
    /// The contract the event happened under, when there is one. It must be the same Book's.
    pub contract: Option<ContractId>,
    /// The event this one corrects, in the same Book. The corrected event is kept.
    pub corrects: Option<EventId>,
    pub description: String,
}

impl EconomicEvent {
    /// The event, checked against its kind: each leg it must carry is there, none it may not carry is, and whatever it points at is in
    /// the same Book.
    pub fn check(self, kinds: &EventTypeRegistry) -> Result<Self, EventError> {
        let kind = kinds.kind(&self.kind)?;
        let has = |leg: Leg, present: bool, what: &str| match (leg, present) {
            (Leg::Must, false) => Err(EventError::Definition(format!(
                "{} needs {what}",
                kind.name.to_lowercase()
            ))),
            (Leg::Never, true) => Err(EventError::Definition(format!(
                "{} has no {what}",
                kind.name.to_lowercase()
            ))),
            _ => Ok(()),
        };
        has(
            kind.money,
            self.effect.money.is_some(),
            "an amount of money",
        )?;
        has(
            kind.resources,
            !self.effect.resources.is_empty(),
            "goods or services that moved",
        )?;
        let counterparty = self
            .participants
            .iter()
            .any(|one| one.role == ParticipantRole::Counterparty);
        has(kind.counterparty, counterparty, "a counterparty")?;
        if self.occurred.day() > self.known.recorded_on {
            return Err(EventError::Definition(
                "an event is not written down before it happens".to_owned(),
            ));
        }
        if let Some(contract) = &self.contract {
            if contract.owner() != self.id.scope() {
                return Err(EventError::ScopeMismatch(format!(
                    "{} is not a contract of {}",
                    contract,
                    self.id.scope()
                )));
            }
        }
        if let Some(earlier) = &self.corrects {
            if earlier.scope() != self.id.scope() {
                return Err(EventError::ScopeMismatch(format!(
                    "{} cannot correct {}, which is another Book's",
                    self.id, earlier
                )));
            }
            if earlier == &self.id {
                return Err(EventError::Definition(
                    "an event does not correct itself".to_owned(),
                ));
            }
        }
        Ok(self)
    }
}
