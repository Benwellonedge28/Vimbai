//! Whether a component is available in a Book now: registered, suited to its profile and applied for it.

use super::registry::ComponentRegistry;
use super::ComponentRecord;
use crate::contracts::Binding;
use crate::foundation::book_type::Classification;

pub fn available(
    registry: &ComponentRegistry,
    classification: &Classification,
    record: &ComponentRecord,
    asked: &Binding,
) -> bool {
    let Some(profile) = classification.profile() else {
        return false;
    };
    matches!(registry.get(&record.component), Some(descriptor) if descriptor.suits.contains(&profile))
        && record.in_effect(asked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::descriptor::ledger;
    use crate::components::record;
    use crate::contracts::Stage;
    use crate::foundation::book_type::BookTypeId;

    #[test]
    fn every_profile_needs_the_record_applied() {
        let mut registry = ComponentRegistry::default();
        registry.register(ledger()).unwrap();
        let applied = record("ledger", 2, Stage::Applied);
        for profile in BookTypeId::ALL {
            let kind = Classification::Resolved {
                profile,
                edition: 1,
            };
            assert!(available(&registry, &kind, &applied, &applied.binding));
            assert!(!available(
                &registry,
                &kind,
                &record("ledger", 2, Stage::Planned),
                &applied.binding
            ));
        }
        let legacy = Classification::Unresolved { legacy_tier: None };
        assert!(!available(&registry, &legacy, &applied, &applied.binding));
    }
}
