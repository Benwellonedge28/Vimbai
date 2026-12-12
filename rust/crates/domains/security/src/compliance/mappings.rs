//! Map reviewed framework references to local controls without asserting coverage.

use serde::Serialize;
use vimbai_store::{read::refused, StoreError};

use super::{frameworks::Framework, Control};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Mapping {
    framework: Framework,
    reference: String,
    control: Control,
}

impl Mapping {
    /// Call from a trusted profile loader. Syntax and surface checks do not establish equivalence.
    pub fn reviewed(
        framework: Framework,
        reference: String,
        control: Control,
    ) -> Result<Self, StoreError> {
        if !framework.admits(&reference, control) {
            return Err(refused("security.compliance.invalid_mapping"));
        }
        Ok(Self {
            framework,
            reference,
            control,
        })
    }

    pub fn framework(&self) -> Framework {
        self.framework
    }
    pub fn reference(&self) -> &str {
        &self.reference
    }
    pub fn control(&self) -> Control {
        self.control
    }
}
