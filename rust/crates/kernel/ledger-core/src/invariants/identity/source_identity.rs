//! A source record is known by its owner and its own stable reference. A label such as "March invoice" could be many records and is
//! never enough.

use crate::foundation::errors::LedgerError;
use crate::model::source_reference::SourceRef;

pub fn check_source(source: &SourceRef) -> Result<(), LedgerError> {
    if source.namespace.trim().is_empty()
        || source.reference.trim().is_empty()
        || source.reference.contains(' ')
    {
        return Err(LedgerError::Unreadable {
            what: "a source by its owner and reference",
            said: source.reference.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_needs_its_owner_and_a_reference_not_a_label() {
        let at = |ns: &str, reference: &str| SourceRef {
            namespace: ns.into(),
            reference: reference.into(),
            version: 1,
        };
        assert!(check_source(&at("invoicing", "INV-7")).is_ok());
        assert!(check_source(&at("", "INV-7")).is_err());
        assert!(check_source(&at("invoicing", "March invoice")).is_err());
    }
}
