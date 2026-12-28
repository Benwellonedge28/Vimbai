//! The digest of everything in a register.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use vimbai_common::cryptography::hashing::sha256;
use vimbai_common::errors::CommonError;
use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::definition::UnitDefinition;
use crate::identity::UnitId;
use crate::UnitError;

/// The same units always give the same identity. Any difference gives another.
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

pub(in crate::registry) fn digest_of(
    units: &BTreeMap<UnitId, Arc<UnitDefinition>>,
    budget: &mut WorkBudget,
) -> Result<RegistrySnapshotId, UnitError> {
    let mut out = Vec::new();
    // each part is written after its length, so no two lists of parts give the same bytes
    let mut write = |part: &str| {
        out.extend_from_slice(&(part.len() as u64).to_be_bytes());
        out.extend_from_slice(part.as_bytes());
    };
    write("units.registry@1");
    write(&units.len().to_string());
    for one in units.values() {
        budget
            .charge(WorkCost::work(1))
            .map_err(CommonError::from)?;
        write(&one.id.to_string());
        write(&one.symbol);
        write(&one.one);
        write(&one.many);
        write(&one.aliases.len().to_string());
        for alias in &one.aliases {
            write(alias);
        }
        write(one.kind.name());
        write(&format!("{:?}", one.kind.dimensions()));
        for part in [Some(&one.size), one.zero.as_ref()] {
            write(&part.map_or_else(
                || "-".to_owned(),
                |part| format!("{}/{}", part.numerator(), part.denominator()),
            ));
        }
        write(&format!("{:?}", one.prefixes));
        write(&one.source);
    }
    Ok(RegistrySnapshotId(sha256(&out).to_string()))
}
