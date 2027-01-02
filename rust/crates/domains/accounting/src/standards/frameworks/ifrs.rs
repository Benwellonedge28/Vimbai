//! IFRS routing, for editions whose source material has been admitted and for the purposes they apply to. That a name
//! appears in the old catalogue does not mean the edition is licensed or approved.

pub mod disclosures;
pub mod measurement;
pub mod presentation;
pub mod recognition;
pub mod transitions;

use super::super::registry::EditionRegistry;

pub fn route(
    registry: &EditionRegistry,
    edition: &str,
    purpose: &str,
    in_legacy_catalogue: bool,
) -> Result<(), String> {
    let _ = in_legacy_catalogue;
    match registry.get("ifrs", edition) {
        Some(found) if found.approved && found.purpose == purpose => Ok(()),
        Some(found) if found.approved => {
            Err(format!("IFRS {edition} is not admitted for {purpose}."))
        }
        _ => Err(format!(
            "IFRS {edition} has not been admitted and approved."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::framework::edition;
    use super::*;

    #[test]
    fn the_legacy_catalogue_is_not_approval() {
        let mut registry = EditionRegistry::default();
        assert!(route(&registry, "2026", "general", true).is_err());
        registry.admit(edition("ifrs", "2026"), "IASB").unwrap();
        assert!(route(&registry, "2026", "general", false).is_ok());
        assert!(route(&registry, "2026", "tax", false).is_err());
    }
}
