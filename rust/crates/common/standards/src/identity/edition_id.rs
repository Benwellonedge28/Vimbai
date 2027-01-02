//! One edition of a standard, written `standard@label`, such as `ifrs/ifrs-for-smes@2015`.

use std::fmt;

use crate::identity::StandardId;
use crate::StandardsError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EditionId {
    standard: StandardId,
    label: String,
}

impl EditionId {
    /// The label is the publisher's own, kept as written; Vimbai never invents one.
    pub fn new(standard: StandardId, label: &str) -> Result<Self, StandardsError> {
        let label = label.trim();
        if label.is_empty() || label.contains('@') || label.len() > 64 {
            return Err(StandardsError::Unreadable {
                what: "an edition's label",
                said: label.to_owned(),
            });
        }
        Ok(Self {
            standard,
            label: label.to_owned(),
        })
    }

    pub fn read(text: &str) -> Result<Self, StandardsError> {
        let (standard, label) = text
            .split_once('@')
            .ok_or_else(|| StandardsError::Unreadable {
                what: "an edition written like ifrs/ifrs-for-smes@2015",
                said: text.to_owned(),
            })?;
        Self::new(StandardId::read(standard)?, label)
    }

    pub fn standard(&self) -> &StandardId {
        &self.standard
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

impl fmt::Display for EditionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.standard, self.label)
    }
}
