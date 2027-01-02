//! Framework providers, looked up by approved framework id and revision. A provider is chosen before it reads any
//! evidence, and it can neither publish rules nor approve itself. Vimbai carries no framework's rule text: each provider
//! routes to requirements admitted through the edition registry.

pub mod ifrs;
pub mod ifrs_for_smes;
pub mod ipsas;
pub mod national_gaap;
pub mod special_purpose;

use super::registry::EditionRegistry;

pub const FRAMEWORKS: [&str; 5] = [
    "ifrs",
    "ifrs_for_smes",
    "ipsas",
    "national_gaap",
    "special_purpose",
];

/// Choose the provider for an approved edition; an unknown framework or unapproved edition is refused.
pub fn provider(
    registry: &EditionRegistry,
    framework: &str,
    edition: &str,
) -> Result<&'static str, String> {
    let known = FRAMEWORKS
        .iter()
        .find(|name| **name == framework)
        .ok_or_else(|| format!("{framework} is not a framework this build serves."))?;
    match registry.get(framework, edition) {
        Some(found) if found.approved => Ok(known),
        Some(_) => Err(format!("{framework} {edition} has not been approved.")),
        None => Err(format!("{framework} {edition} has not been admitted.")),
    }
}

#[cfg(test)]
mod tests {
    use super::super::framework::{edition, Edition};
    use super::*;

    #[test]
    fn a_provider_needs_an_approved_edition() {
        let mut registry = EditionRegistry::default();
        registry.admit(edition("ifrs", "2026"), "IASB").unwrap();
        registry
            .admit(
                Edition {
                    approved: false,
                    ..edition("ipsas", "2026")
                },
                "IPSASB",
            )
            .unwrap();
        assert_eq!(provider(&registry, "ifrs", "2026").unwrap(), "ifrs");
        assert!(provider(&registry, "ipsas", "2026").is_err());
        assert!(provider(&registry, "made_up", "1").is_err());
    }
}
