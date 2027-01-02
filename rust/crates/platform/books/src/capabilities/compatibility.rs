//! Which version of a capability an older or newer client may use. A version this engine does not know is refused; it
//! is never quietly handed to the older action.

use super::definition::CapabilityId;
use super::registry::CapabilityRegistry;
use crate::errors::BookError;

pub fn accept<'a>(
    registry: &'a CapabilityRegistry,
    asked: &CapabilityId,
) -> Result<&'a CapabilityId, BookError> {
    registry
        .get(asked)
        .map(|definition| &definition.id)
        .ok_or_else(|| {
            BookError::UnsupportedEdition(format!(
                "{} version {} is not known here; it is not run as an older version.",
                asked.name, asked.version
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::definition::Definition;

    #[test]
    fn an_unknown_newer_version_is_refused_not_downgraded() {
        let mut registry = CapabilityRegistry::default();
        registry
            .register(Definition {
                id: CapabilityId::new("invoices", 1),
                owner_supports: true,
                offered_to: vec![],
                depends_on: vec![],
                paid: false,
            })
            .unwrap();
        assert!(accept(&registry, &CapabilityId::new("invoices", 1)).is_ok());
        assert!(matches!(
            accept(&registry, &CapabilityId::new("invoices", 3)),
            Err(BookError::UnsupportedEdition(_))
        ));
    }
}
