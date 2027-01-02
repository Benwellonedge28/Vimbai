//! A business fact as a producer states it: an immutable record of something that happened, with the source and
//! evidence behind it, the day it took effect, the day it was recorded, and its typed quantities. Stating a fact is
//! not recognising it, and never posts anything.

use serde_json::Value;
use vimbai_common::Money;

use super::types::FactKind;

/// One typed quantity: an exact amount and what it is counted in (a currency or a unit).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantity {
    pub name: String,
    pub amount: String,
    pub unit: String,
}

impl Quantity {
    /// The amount as an exact decimal, or why it is not one.
    pub fn exact(&self) -> Result<Money, String> {
        Money::parse(&self.amount)
            .map_err(|error| format!("{} is not an exact amount: {error}", self.name))
    }
}

/// A fact, as stated. Nothing in it is changed once made; a correction is a new edition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BusinessFact {
    pub id: String,
    pub edition: u32,
    pub schema_version: u32,
    pub producer: String,
    pub scope: String,
    pub kind: FactKind,
    pub effective_on: String,
    pub recorded_at: String,
    pub quantities: Vec<Quantity>,
    pub evidence: Vec<String>,
    /// Semantic identifiers the producer marks mandatory; an engine that does not know one must refuse the fact.
    pub mandatory_semantics: Vec<String>,
    /// Optional extensions, kept as stated and not interpreted.
    pub extensions: Value,
    pub corrects: Option<(String, u32)>,
}

impl BusinessFact {
    pub fn quantity(&self, name: &str) -> Option<&Quantity> {
        self.quantities.iter().find(|one| one.name == name)
    }
}

#[cfg(test)]
pub(crate) fn sample(kind: FactKind) -> BusinessFact {
    BusinessFact {
        id: "fact-1".into(),
        edition: 1,
        schema_version: 1,
        producer: "producer-a".into(),
        scope: "book-b".into(),
        kind,
        effective_on: "2027-01-02".into(),
        recorded_at: "2027-01-02T09:00:00Z".into(),
        quantities: vec![Quantity {
            name: "consideration".into(),
            amount: "25.00".into(),
            unit: "USD".into(),
        }],
        evidence: vec!["invoice-17".into()],
        mandatory_semantics: vec![],
        extensions: Value::Null,
        corrects: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantities_are_exact_and_named() {
        let fact = sample(FactKind::Sale);
        assert_eq!(
            fact.quantity("consideration").unwrap().exact().unwrap(),
            Money::parse("25.00").unwrap()
        );
        let bad = Quantity {
            name: "x".into(),
            amount: "twenty".into(),
            unit: "USD".into(),
        };
        assert!(bad.exact().is_err());
    }
}
