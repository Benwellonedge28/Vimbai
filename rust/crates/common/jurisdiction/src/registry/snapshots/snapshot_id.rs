//! The digest of everything a register holds.

use std::fmt;

use vimbai_common::cryptography::hashing::sha256;

use crate::authorities::{AuthorityDefinition, AuthoritySuccession};
use crate::definition::JurisdictionDefinition;
use crate::recognition::RecognitionClaim;
use crate::relationships::Relationship;
use crate::temporal::EffectivePeriod;

/// The same places and relationships always give the same identity. Any difference gives another.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct RegistrySnapshotId(String);

impl RegistrySnapshotId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RegistrySnapshotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Both lists have to be in order already.
pub(in crate::registry) fn digest_of(
    edition: &str,
    definitions: &[JurisdictionDefinition],
    relationships: &[Relationship],
    authorities: &[AuthorityDefinition],
    successions: &[AuthoritySuccession],
    claims: &[RecognitionClaim],
) -> RegistrySnapshotId {
    let mut out = Vec::new();
    // each part is written after its length, so no two lists of parts give the same bytes
    let mut write = |part: &str| {
        out.extend_from_slice(&(part.len() as u64).to_be_bytes());
        out.extend_from_slice(part.as_bytes());
    };
    let period = |period: EffectivePeriod| period.to_string();
    write("jurisdiction.registry@2");
    write(edition);
    write(&definitions.len().to_string());
    for one in definitions {
        write(&one.id().to_string());
        write(one.kind().name());
        write(&period(one.existence()));
        write(&period(one.known_period().as_period()));
        write(one.source().as_str());
        write(&one.names().len().to_string());
        for name in one.names() {
            write(name.language());
            write(name.text());
            write(&period(name.period()));
        }
        write(&one.codes().len().to_string());
        for held in one.codes() {
            write(held.code.scheme().name());
            write(held.code.scheme().edition().unwrap_or("-"));
            write(held.code.value());
            write(&period(held.period));
        }
    }
    write(&relationships.len().to_string());
    for one in relationships {
        write(&one.from().to_string());
        write(one.kind().name());
        write(&one.to().to_string());
        write(&period(one.period()));
        write(&period(one.known_period().as_period()));
        write(one.source().as_str());
    }
    write(&authorities.len().to_string());
    for one in authorities {
        write(&one.id().to_string());
        write(&one.place().to_string());
        write(
            &one.kinds()
                .iter()
                .map(|kind| kind.name())
                .collect::<Vec<_>>()
                .join(","),
        );
        write(&period(one.existence()));
        write(&period(one.known_period().as_period()));
        write(one.source().as_str());
        write(&one.names().len().to_string());
        for name in one.names() {
            write(name.language());
            write(name.text());
            write(&period(name.period()));
        }
        write(&one.mandate().len().to_string());
        for law in one.mandate() {
            write(law.as_str());
        }
    }
    write(&successions.len().to_string());
    for one in successions {
        write(&one.later.to_string());
        write(&one.earlier.to_string());
        write(&period(one.period));
        write(&period(one.known.as_period()));
        write(one.source.as_str());
    }
    write(&claims.len().to_string());
    for one in claims {
        write(&one.claimant().to_string());
        write(one.position().name());
        write(&one.subject().to_string());
        write(&period(one.period()));
        write(&period(one.known_period().as_period()));
        write(one.source().as_str());
    }
    RegistrySnapshotId(format!("sha256:{}", sha256(&out).hex()))
}
