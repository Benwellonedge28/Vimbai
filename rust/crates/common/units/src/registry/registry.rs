//! The register, which cannot be changed once it is built.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use vimbai_common::validation::{WorkBudget, WorkCost};

use super::{RegistryBuilder, RegistrySnapshotId};
use crate::definition::UnitDefinition;
use crate::identity::UnitId;

/// Units without their prefixes: the gram is here, and the kilogram is made from it when it is asked for.
#[derive(Clone, Debug)]
pub struct UnitRegistry {
    pub(super) units: BTreeMap<UnitId, Arc<UnitDefinition>>,
    pub(super) snapshot: RegistrySnapshotId,
}

/// The units everybody knows. They are read once.
///
/// # Panics
///
/// If the tables of this program contradict themselves. A test builds them.
pub fn bundled() -> &'static UnitRegistry {
    static ALL: OnceLock<UnitRegistry> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut budget = WorkBudget::new(WorkCost {
            work: 10_000_000,
            bytes: 100_000_000,
        });
        RegistryBuilder::known(&mut budget)
            .and_then(|builder| builder.build(&mut budget))
            .expect("the tables of units agree")
    })
}

impl UnitRegistry {
    pub fn units(&self) -> impl Iterator<Item = &UnitDefinition> {
        self.units.values().map(AsRef::as_ref)
    }

    pub fn snapshot_id(&self) -> &RegistrySnapshotId {
        &self.snapshot
    }
}
