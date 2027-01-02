//! The edition registry: edition ids, source citations, admission approvals and release history. An edition is never
//! changed after it is admitted, and an edition that is not supported stays inert.

use std::collections::BTreeMap;

use super::framework::Edition;

#[derive(Default)]
pub struct EditionRegistry {
    pub editions: BTreeMap<(String, String), Edition>,
    pub citations: BTreeMap<(String, String), String>,
}

impl EditionRegistry {
    pub fn admit(&mut self, edition: Edition, citation: &str) -> Result<(), String> {
        let key = (edition.framework.clone(), edition.edition.clone());
        if citation.trim().is_empty() {
            return Err(format!("{} {} has no source citation.", key.0, key.1));
        }
        if let Some(held) = self.editions.get(&key) {
            if held != &edition {
                return Err(format!(
                    "{} {} is already admitted and does not change.",
                    key.0, key.1
                ));
            }
            return Ok(());
        }
        self.citations.insert(key.clone(), citation.to_owned());
        self.editions.insert(key, edition);
        Ok(())
    }

    /// Editions that can be used: approved ones only.
    pub fn usable(&self) -> impl Iterator<Item = &Edition> {
        self.editions.values().filter(|edition| edition.approved)
    }

    pub fn get(&self, framework: &str, edition: &str) -> Option<&Edition> {
        self.editions
            .get(&(framework.to_owned(), edition.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::super::framework::edition;
    use super::*;

    #[test]
    fn an_admitted_edition_is_immutable_and_an_unapproved_one_inert() {
        let mut registry = EditionRegistry::default();
        registry
            .admit(edition("ifrs", "2026"), "IASB bound volume 2026")
            .unwrap();
        let mut changed = edition("ifrs", "2026");
        changed.requirements.push("req-3".into());
        assert!(registry.admit(changed, "x").is_err());
        assert!(registry.admit(edition("ifrs", "2027"), "").is_err());
        registry
            .admit(
                super::super::framework::Edition {
                    approved: false,
                    ..edition("ipsas", "2026")
                },
                "IPSASB 2026",
            )
            .unwrap();
        assert_eq!(registry.usable().count(), 1);
    }
}
