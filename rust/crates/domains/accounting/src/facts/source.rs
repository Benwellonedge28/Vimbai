//! Fact sources: a fact is read at its exact authorised version from the producer registered for it, and nothing else
//! in the Book is pulled in with it.

use std::collections::BTreeMap;

use super::business_fact::BusinessFact;

#[derive(Default)]
pub struct Sources {
    /// Producer to the fact kinds it is registered for.
    pub registered: BTreeMap<String, Vec<String>>,
}

impl Sources {
    pub fn admit(&self, fact: &BusinessFact, authorised_scopes: &[&str]) -> Result<(), String> {
        let kinds = self
            .registered
            .get(&fact.producer)
            .ok_or_else(|| format!("{} is not a registered producer.", fact.producer))?;
        if !kinds.iter().any(|kind| kind == fact.kind.name()) {
            return Err(format!(
                "{} is not registered to report a {}.",
                fact.producer,
                fact.kind.name()
            ));
        }
        if !authorised_scopes
            .iter()
            .any(|scope| fact.scope.starts_with(scope))
        {
            return Err(format!(
                "{} is outside the scopes this reader may see.",
                fact.scope
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::business_fact::sample;
    use super::super::types::FactKind;
    use super::*;

    #[test]
    fn a_fact_comes_from_its_registered_producer_in_scope() {
        let sources = Sources {
            registered: BTreeMap::from([("producer-a".into(), vec!["sale".into()])]),
        };
        assert!(sources.admit(&sample(FactKind::Sale), &["book-b"]).is_ok());
        assert!(sources
            .admit(&sample(FactKind::Purchase), &["book-b"])
            .is_err());
        assert!(sources.admit(&sample(FactKind::Sale), &["book-c"]).is_err());
    }
}
