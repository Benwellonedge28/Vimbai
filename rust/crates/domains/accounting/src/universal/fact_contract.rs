//! The economic fact contract (ECONOMIC-FACT-CONTRACT): every fact carries a stable identity, a schema version, where
//! it came from, when it took effect and when it was recorded, its scope, typed quantities, evidence and correction
//! lineage. Units, currencies, scope and schema are checked; a mandatory meaning this engine does not know fails
//! plainly, and optional extensions are kept without being read.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::{currencies, dates};

use crate::facts::business_fact::BusinessFact;

/// What a quantity is counted in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnitKind {
    /// Any ISO 4217 currency.
    Currency,
    /// A named physical or other unit, such as kWh or head.
    Unit(String),
}

/// A fact schema: its semantic identifier, version, and the quantities it may carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactSchema {
    pub semantic: String,
    pub version: u32,
    pub quantities: BTreeMap<String, UnitKind>,
}

/// Schemas and semantic identifiers this engine understands. Adding one is data, not code.
#[derive(Clone, Debug, Default)]
pub struct SchemaRegistry {
    pub schemas: BTreeMap<(String, u32), FactSchema>,
    pub semantics: BTreeSet<String>,
}

impl SchemaRegistry {
    pub fn register(&mut self, schema: FactSchema) {
        self.semantics.insert(schema.semantic.clone());
        self.schemas
            .insert((schema.semantic.clone(), schema.version), schema);
    }

    pub fn know(&mut self, semantic: &str) {
        self.semantics.insert(semantic.to_owned());
    }

    pub fn versions(&self, semantic: &str) -> Vec<u32> {
        self.schemas
            .keys()
            .filter(|(name, _)| name == semantic)
            .map(|(_, version)| *version)
            .collect()
    }

    /// Check a fact against the contract. Each problem is named; none is guessed around.
    pub fn validate(&self, fact: &BusinessFact) -> Result<&FactSchema, String> {
        if fact.id.trim().is_empty() {
            return Err("A fact needs a stable identity.".into());
        }
        if fact.producer.trim().is_empty() {
            return Err("A fact needs to say who produced it.".into());
        }
        if fact.scope.trim().is_empty() {
            return Err("A fact needs a scope.".into());
        }
        if fact.edition == 0 {
            return Err("A fact's first edition is 1.".into());
        }
        if dates::day_of(&fact.effective_on).is_none() {
            return Err(format!("{} is not an effective date.", fact.effective_on));
        }
        if fact.recorded_at.trim().is_empty() {
            return Err("A fact needs the time it was recorded.".into());
        }
        if fact.evidence.is_empty() {
            return Err("A fact needs at least one evidence reference.".into());
        }
        match &fact.corrects {
            Some((id, edition)) if id != &fact.id || *edition >= fact.edition => {
                return Err("A correction names an earlier edition of the same fact.".into());
            }
            None if fact.edition > 1 => {
                return Err("A later edition names the edition it corrects.".into())
            }
            _ => {}
        }
        for meaning in &fact.mandatory_semantics {
            if !self.semantics.contains(meaning) {
                return Err(format!(
                    "This engine does not understand {meaning}, which the fact marks mandatory."
                ));
            }
        }
        let schema = self
            .schemas
            .get(&(fact.kind.name().to_owned(), fact.schema_version))
            .ok_or_else(|| {
                format!(
                    "Schema {} version {} is not one this engine reads.",
                    fact.kind.name(),
                    fact.schema_version
                )
            })?;
        for quantity in &fact.quantities {
            let unit = schema.quantities.get(&quantity.name).ok_or_else(|| {
                format!(
                    "{} version {} has no quantity called {}.",
                    schema.semantic, schema.version, quantity.name
                )
            })?;
            quantity.exact()?;
            match unit {
                UnitKind::Currency => {
                    currencies::currency(&quantity.unit)?;
                }
                UnitKind::Unit(expected) if expected != &quantity.unit => {
                    return Err(format!(
                        "{} is counted in {expected}, not {}.",
                        quantity.name, quantity.unit
                    ));
                }
                UnitKind::Unit(_) => {}
            }
        }
        Ok(schema)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::business_fact::{sample, Quantity};
    use crate::facts::types::FactKind;

    fn registry() -> SchemaRegistry {
        let mut registry = SchemaRegistry::default();
        registry.register(FactSchema {
            semantic: "sale".into(),
            version: 1,
            quantities: BTreeMap::from([
                ("consideration".into(), UnitKind::Currency),
                ("delivered".into(), UnitKind::Unit("each".into())),
            ]),
        });
        registry
    }

    #[test]
    fn a_complete_fact_passes() {
        assert!(registry().validate(&sample(FactKind::Sale)).is_ok());
    }

    #[test]
    fn units_currencies_and_schemas_are_checked() {
        let registry = registry();
        let mut fact = sample(FactKind::Sale);
        fact.quantities[0].unit = "XXQ".into();
        assert!(registry.validate(&fact).is_err());
        let mut fact = sample(FactKind::Sale);
        fact.quantities.push(Quantity {
            name: "delivered".into(),
            amount: "3".into(),
            unit: "kg".into(),
        });
        assert!(registry.validate(&fact).unwrap_err().contains("each"));
        let mut fact = sample(FactKind::Sale);
        fact.schema_version = 9;
        assert!(registry.validate(&fact).is_err());
    }

    #[test]
    fn an_unknown_mandatory_meaning_fails_and_an_extension_is_kept() {
        let registry = registry();
        let mut fact = sample(FactKind::Sale);
        fact.extensions = serde_json::json!({"anything": [1, 2]});
        assert!(registry.validate(&fact).is_ok());
        fact.mandatory_semantics = vec!["carbon-credit".into()];
        assert!(registry
            .validate(&fact)
            .unwrap_err()
            .contains("carbon-credit"));
    }

    #[test]
    fn correction_lineage_must_point_back() {
        let registry = registry();
        let mut fact = sample(FactKind::Sale);
        fact.edition = 2;
        assert!(registry.validate(&fact).is_err());
        fact.corrects = Some(("fact-1".into(), 1));
        assert!(registry.validate(&fact).is_ok());
        fact.corrects = Some(("other".into(), 1));
        assert!(registry.validate(&fact).is_err());
    }
}
