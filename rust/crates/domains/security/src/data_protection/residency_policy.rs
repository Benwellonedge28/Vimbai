//! Match an exact destination to its operator-declared placement.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use vimbai_store::{read::refused, StoreError};

use crate::{foundation::validation::identifier, policies::versioning::epoch::validate_revision};

use super::encryption_policy::DestinationProtection;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ResidencyPolicy {
    allowed_regions: BTreeSet<String>,
    placements: BTreeMap<String, Placement>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Placement {
    region: String,
    protection: DestinationProtection,
}

impl ResidencyPolicy {
    pub(super) fn validate(&self) -> Result<(), StoreError> {
        if self.allowed_regions.is_empty() {
            return Err(refused("security.recovery.residency_policy_empty"));
        }
        for region in &self.allowed_regions {
            identifier(region).map_err(|error| refused(error.code()))?;
        }
        for (digest, placement) in &self.placements {
            validate_revision(digest)?;
            if !self.allowed_regions.contains(&placement.region) {
                return Err(refused("security.recovery.destination_region_forbidden"));
            }
        }
        Ok(())
    }

    pub(super) fn protection(
        &self,
        exact_destination: &str,
    ) -> Result<DestinationProtection, StoreError> {
        self.placements
            .get(exact_destination)
            .filter(|placement| self.allowed_regions.contains(&placement.region))
            .map(|placement| placement.protection)
            .ok_or_else(|| {
                StoreError::Forbidden(
                    "security.recovery.destination_outside_declared_residency".into(),
                )
            })
    }
}
