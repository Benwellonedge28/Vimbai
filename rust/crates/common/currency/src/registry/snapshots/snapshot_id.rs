//! The digest of everything a register holds.

use std::fmt;

use vimbai_common::cryptography::hashing::sha256;

use crate::definition::CurrencyDefinition;
use crate::issuing_authorities::Issuance;
use crate::jurisdiction::CurrencyUsage;
use crate::monetary_unions::MonetaryUnion;
use crate::redenomination::Redenomination;

/// The same currencies and changes always give the same identity. Any difference gives another.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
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

/// Every list has to be in order already.
pub(in crate::registry) fn digest_of(
    definitions: &[CurrencyDefinition],
    changes: &[Redenomination],
    usages: &[CurrencyUsage],
    unions: &[MonetaryUnion],
    issuances: &[Issuance],
) -> RegistrySnapshotId {
    let mut out = Vec::new();
    // each part is written after its length, so no two lists of parts give the same bytes
    let mut write = |part: &str| {
        out.extend_from_slice(&(part.len() as u64).to_be_bytes());
        out.extend_from_slice(part.as_bytes());
    };
    let day = |day: Option<vimbai_common::temporal::CivilDate>| {
        day.map_or_else(|| "-".to_owned(), |day| day.day_number().to_string())
    };
    write("currency.registry@2");
    write(&definitions.len().to_string());
    for one in definitions {
        write(&one.id.to_string());
        write(one.code.as_str());
        write(
            &one.numeric
                .map_or_else(|| "-".into(), |code| code.to_string()),
        );
        write(&one.name);
        write(one.class.as_str());
        write(&format!("{:?}", one.minor_units));
        write(&day(one.period.first()));
        write(&day(one.period.last()));
        write(one.source.as_str());
    }
    for one in changes {
        write(&one.from().to_string());
        write(&one.to().to_string());
        write(&one.ratio().old_units().to_every_place());
        write(&day(Some(one.effective())));
        write(one.source().as_str());
    }
    for one in usages {
        write("usage");
        write(one.place.as_str());
        write(&one.currency.to_string());
        write(one.role.as_str());
        write(&day(one.period.first()));
        write(&day(one.period.last()));
        write(one.source.as_str());
    }
    for one in unions {
        write("union");
        write(one.name());
        write(&one.currency().to_string());
        write(one.source().as_str());
        for member in one.members() {
            write(member.place.as_str());
            write(&day(member.period.first()));
            write(&day(member.period.last()));
        }
    }
    for one in issuances {
        write("issuer");
        write(&one.currency.to_string());
        write(one.authority.name());
        write(one.authority.kind().as_str());
        write(&day(one.period.first()));
        write(&day(one.period.last()));
        write(one.source.as_str());
    }
    RegistrySnapshotId(sha256(&out).hex())
}
