//! Require the durable confirmation for an otherwise valid earlier submission.

use vimbai_store::{BookScope, Graph, StoreError};

use crate::{
    offline_security::transactions::{
        provisional_evidence::ProvisionalJournal, sequence_requirements::SequenceAnchor,
    },
    transaction_security::replay::{
        duplicate_detection,
        sequence_policy::{classify, Position},
    },
};

pub(crate) fn check_order(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    device: &str,
    journal: &ProvisionalJournal,
    retained_head: Option<&SequenceAnchor>,
) -> Result<(), StoreError> {
    let current = journal.anchor();
    match classify(current, journal.previous_submission(), retained_head)? {
        Position::Advance => Ok(()),
        Position::ExactHead | Position::Historical => {
            duplicate_detection::require_confirmation(graph, scope, device, current)
        }
    }
}
