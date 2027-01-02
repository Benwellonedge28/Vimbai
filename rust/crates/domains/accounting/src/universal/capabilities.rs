//! Capability negotiation (CAPABILITY-NEGOTIATION): the engine states which fact schema versions, treatments,
//! consistency modes and evidence kinds it supports, and a caller agrees a version before anything runs. Something it
//! cannot do is answered plainly. Knowing what is offered grants nothing: authorisation is a separate check, and there is
//! no list of allowed callers.

use std::collections::BTreeSet;

use super::fact_contract::SchemaRegistry;
use super::treatments::Registry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub schemas: Vec<(String, Vec<u32>)>,
    pub treatments: Vec<(String, u32)>,
    pub consistency_modes: Vec<String>,
    pub evidence_kinds: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Negotiated {
    Agreed { semantic: String, version: u32 },
    Unsupported { what: String },
}

pub const CONSISTENCY_MODES: [&str; 3] = ["committed", "provisional", "snapshot"];

pub fn offer(schemas: &SchemaRegistry, treatments: &Registry) -> Offer {
    let semantics: BTreeSet<&String> = schemas.schemas.keys().map(|(name, _)| name).collect();
    let evidence: BTreeSet<String> = treatments
        .active()
        .flat_map(|treatment| treatment.evidence.iter().cloned())
        .collect();
    Offer {
        schemas: semantics
            .into_iter()
            .map(|name| (name.clone(), schemas.versions(name)))
            .collect(),
        treatments: treatments
            .active()
            .map(|treatment| (treatment.id.clone(), treatment.version))
            .collect(),
        consistency_modes: CONSISTENCY_MODES
            .iter()
            .map(|mode| mode.to_string())
            .collect(),
        evidence_kinds: evidence.into_iter().collect(),
    }
}

/// Agree the highest version both sides speak, or say what is missing.
pub fn negotiate(offer: &Offer, semantic: &str, caller_versions: &[u32], mode: &str) -> Negotiated {
    if !offer.consistency_modes.iter().any(|held| held == mode) {
        return Negotiated::Unsupported {
            what: format!("the {mode} consistency mode"),
        };
    }
    let Some((_, ours)) = offer.schemas.iter().find(|(name, _)| name == semantic) else {
        return Negotiated::Unsupported {
            what: format!("facts of kind {semantic}"),
        };
    };
    match ours
        .iter()
        .filter(|version| caller_versions.contains(version))
        .max()
    {
        Some(version) => Negotiated::Agreed {
            semantic: semantic.to_owned(),
            version: *version,
        },
        None => Negotiated::Unsupported {
            what: format!("{semantic} in versions {caller_versions:?}; this engine reads {ours:?}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::fact_contract::FactSchema;
    use super::*;

    fn engine_offer() -> Offer {
        let mut schemas = SchemaRegistry::default();
        for version in [1, 2] {
            schemas.register(FactSchema {
                semantic: "sale".into(),
                version,
                quantities: BTreeMap::new(),
            });
        }
        offer(&schemas, &Registry::default())
    }

    #[test]
    fn the_highest_shared_version_is_agreed() {
        assert_eq!(
            negotiate(&engine_offer(), "sale", &[1, 2, 3], "committed"),
            Negotiated::Agreed {
                semantic: "sale".into(),
                version: 2
            }
        );
    }

    #[test]
    fn what_is_missing_is_said() {
        let offer = engine_offer();
        assert!(matches!(
            negotiate(&offer, "sale", &[3], "committed"),
            Negotiated::Unsupported { .. }
        ));
        assert!(matches!(
            negotiate(&offer, "lease", &[1], "committed"),
            Negotiated::Unsupported { .. }
        ));
        assert!(matches!(
            negotiate(&offer, "sale", &[1], "eventual"),
            Negotiated::Unsupported { .. }
        ));
    }
}
