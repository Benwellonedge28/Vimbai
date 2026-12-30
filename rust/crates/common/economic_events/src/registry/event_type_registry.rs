//! Each kind of event, its family and which legs it carries.

use crate::events::EventFamily;
use crate::EventError;

/// Whether a kind of event carries a leg: never, it may, or it must.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    Never,
    May,
    Must,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventType {
    pub key: &'static str,
    pub name: &'static str,
    pub family: EventFamily,
    pub money: Leg,
    pub resources: Leg,
    pub counterparty: Leg,
}

/// Fixed data, checked as a whole: no key twice.
#[derive(Clone, Debug)]
pub struct EventTypeRegistry {
    types: Vec<EventType>,
}

const BUNDLED: &[EventType] = &[
    EventType {
        key: "order",
        name: "An order taken",
        family: EventFamily::Commitment,
        money: Leg::May,
        resources: Leg::Must,
        counterparty: Leg::Must,
    },
    EventType {
        key: "sale",
        name: "A sale agreed",
        family: EventFamily::Exchange,
        money: Leg::Must,
        resources: Leg::May,
        counterparty: Leg::Must,
    },
    EventType {
        key: "delivery",
        name: "Goods delivered",
        family: EventFamily::Transfer,
        money: Leg::Never,
        resources: Leg::Must,
        counterparty: Leg::Must,
    },
    EventType {
        key: "acceptance",
        name: "Goods accepted",
        family: EventFamily::Acceptance,
        money: Leg::Never,
        resources: Leg::Must,
        counterparty: Leg::Must,
    },
    EventType {
        key: "receipt",
        name: "Money received",
        family: EventFamily::Settlement,
        money: Leg::Must,
        resources: Leg::Never,
        counterparty: Leg::Must,
    },
    EventType {
        key: "payment",
        name: "Money paid",
        family: EventFamily::Settlement,
        money: Leg::Must,
        resources: Leg::Never,
        counterparty: Leg::Must,
    },
];

impl EventTypeRegistry {
    pub fn build(types: Vec<EventType>) -> Result<Self, EventError> {
        for (at, one) in types.iter().enumerate() {
            if types[..at].iter().any(|earlier| earlier.key == one.key) {
                return Err(EventError::Definition(format!(
                    "the kind {} is held twice",
                    one.key
                )));
            }
        }
        Ok(Self { types })
    }

    pub fn bundled() -> Self {
        Self {
            types: BUNDLED.to_vec(),
        }
    }

    pub fn kind(&self, key: &str) -> Result<&EventType, EventError> {
        self.types
            .iter()
            .find(|one| one.key == key)
            .ok_or_else(|| EventError::Unreadable {
                what: "a kind of event held",
                said: key.to_owned(),
            })
    }

    pub fn kinds(&self) -> impl Iterator<Item = &EventType> {
        self.types.iter()
    }
}
