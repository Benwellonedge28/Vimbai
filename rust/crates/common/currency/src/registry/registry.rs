//! The register.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::{RegistryBuilder, RegistrySnapshotId};
use crate::definition::CurrencyDefinition;
use crate::identity::{AlphabeticCode, CurrencyId};
use crate::redenomination::Redenomination;
use crate::standards::iso_4217;

/// Every currency of one snapshot. It cannot change; an addition makes another register with another snapshot identity.
#[derive(Clone, Debug)]
pub struct CurrencyRegistry {
    pub(super) definitions: Vec<CurrencyDefinition>,
    pub(super) changes: Vec<Redenomination>,
    pub(super) by_id: BTreeMap<CurrencyId, usize>,
    pub(super) by_code: BTreeMap<AlphabeticCode, Vec<usize>>,
    pub(super) snapshot: RegistrySnapshotId,
}

impl CurrencyRegistry {
    /// In the order of their identities.
    pub fn definitions(&self) -> &[CurrencyDefinition] {
        &self.definitions
    }

    pub fn redenominations(&self) -> &[Redenomination] {
        &self.changes
    }

    pub fn snapshot_id(&self) -> &RegistrySnapshotId {
        &self.snapshot
    }

    pub fn by_identity(&self, id: &CurrencyId) -> Option<&CurrencyDefinition> {
        self.by_id.get(id).map(|&at| &self.definitions[at])
    }
}

/// The register that comes with the program. It needs no network and no file.
pub fn bundled() -> &'static CurrencyRegistry {
    static BUNDLED: OnceLock<CurrencyRegistry> = OnceLock::new();
    BUNDLED.get_or_init(|| {
        iso_4217::every_currency()
            .and_then(|(definitions, changes)| {
                let builder = definitions
                    .into_iter()
                    .fold(RegistryBuilder::new(), RegistryBuilder::currency);
                changes
                    .into_iter()
                    .fold(builder, RegistryBuilder::change)
                    .build()
            })
            .expect("the currencies that come with the program agree with each other")
    })
}
