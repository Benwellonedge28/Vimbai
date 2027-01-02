//! The components a component needs. A component whose needs are missing is not available; the gap is named.

use super::registry::ComponentRegistry;

/// The components `id` needs that are not registered, in order.
pub fn missing(registry: &ComponentRegistry, id: &str) -> Vec<String> {
    registry
        .get(id)
        .map(|descriptor| {
            descriptor
                .needs
                .iter()
                .filter(|need| registry.get(need).is_none())
                .cloned()
                .collect()
        })
        .unwrap_or_else(|| vec![id.to_owned()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::descriptor::{ledger, ComponentDescriptor};

    #[test]
    fn a_missing_need_is_named() {
        let mut registry = ComponentRegistry::default();
        let payroll = ComponentDescriptor {
            id: "payroll".into(),
            needs: vec!["ledger".into(), "tax".into()],
            ..ledger()
        };
        registry.register(payroll).unwrap();
        registry.register(ledger()).unwrap();
        assert_eq!(missing(&registry, "payroll"), ["tax"]);
        assert_eq!(missing(&registry, "budget"), ["budget"]);
    }
}
