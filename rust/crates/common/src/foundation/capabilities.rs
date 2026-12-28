//! What an implementation says it can do.

use std::collections::BTreeSet;

use super::semantics::{validate_semantics, SemanticEdition};
use super::types::Name;
use crate::errors::CompatibilityError;

/// One operation, under one edition of its rules.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CapabilityId {
    pub operation: Name,
    pub edition: u32,
}

impl CapabilityId {
    pub fn new(operation: Name, edition: u32) -> Self {
        CapabilityId { operation, edition }
    }
}

/// Everything an implementation declares. What is not declared is not supported, whatever the implementation seems to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilitySet {
    contract: SemanticEdition,
    supported: BTreeSet<CapabilityId>,
}

impl CapabilitySet {
    pub fn new(
        contract: SemanticEdition,
        supported: impl IntoIterator<Item = CapabilityId>,
    ) -> Self {
        CapabilitySet {
            contract,
            supported: supported.into_iter().collect(),
        }
    }

    /// Refuse a set written against another edition of the contract, before anything in it is relied on.
    pub fn under(&self, contract: &SemanticEdition) -> Result<&Self, CompatibilityError> {
        validate_semantics(&self.contract, contract)?;
        Ok(self)
    }
}

/// Continue only if the operation is declared, in that edition. There is no nearest match.
pub fn require_capability(
    set: &CapabilitySet,
    required: &CapabilityId,
) -> Result<(), CompatibilityError> {
    if set.supported.contains(required) {
        Ok(())
    } else if set
        .supported
        .iter()
        .any(|declared| declared.operation == required.operation)
    {
        Err(CompatibilityError::UnknownEdition)
    } else {
        Err(CompatibilityError::UnsupportedCapability)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capability(operation: &str, edition: u32) -> CapabilityId {
        CapabilityId::new(Name::new(operation).expect("a name"), edition)
    }

    fn contract(edition: u32) -> SemanticEdition {
        SemanticEdition::new(Name::new("common.numbers").expect("a name"), edition)
            .expect("an edition")
    }

    #[test]
    fn an_exact_conversion_is_not_replaced_by_a_rounded_one() {
        let set = CapabilitySet::new(contract(1), [capability("convert.rounded", 1)]);
        assert_eq!(
            require_capability(&set, &capability("convert.rounded", 1)),
            Ok(())
        );
        assert_eq!(
            require_capability(&set, &capability("convert.exact", 1)),
            Err(CompatibilityError::UnsupportedCapability)
        );
        assert_eq!(
            require_capability(&set, &capability("convert.rounded", 2)),
            Err(CompatibilityError::UnknownEdition)
        );
    }

    #[test]
    fn declaring_nothing_supports_nothing() {
        let set = CapabilitySet::new(contract(1), []);
        assert_eq!(
            require_capability(&set, &capability("convert.exact", 1)),
            Err(CompatibilityError::UnsupportedCapability)
        );
    }

    #[test]
    fn a_set_written_for_another_contract_is_refused() {
        let set = CapabilitySet::new(contract(1), []);
        assert!(set.under(&contract(1)).is_ok());
        assert_eq!(
            set.under(&contract(2)).map(drop),
            Err(CompatibilityError::UnknownEdition)
        );
    }
}
