//! Where an entry came from: the source record, the module that made it, and who asked. Provenance explains an entry; it never changes
//! what the entry says.

use crate::model::source_reference::SourceRef;
use crate::security_contracts::actor_reference::ActorRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    pub source: Option<SourceRef>,
    pub module: String,
    pub asked_by: Option<ActorRef>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_typed_by_hand_has_a_module_and_no_source_record() {
        let manual = Provenance {
            source: None,
            module: "Manual".into(),
            asked_by: None,
        };
        assert_eq!(manual.module, "Manual");
        assert!(manual.source.is_none());
    }
}
