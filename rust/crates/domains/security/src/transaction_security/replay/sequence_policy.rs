//! Classify a signed submission against a retained anchor without accepting a fork.

use vimbai_store::StoreError;

use crate::{
    offline_security::transactions::sequence_requirements::SequenceAnchor,
    synchronisation_security::conflict_evidence,
};

#[derive(Clone, Copy)]
pub(crate) enum Position {
    Advance,
    ExactHead,
    Historical,
}

pub(crate) fn classify(
    current: &SequenceAnchor,
    predecessor: Option<&str>,
    retained: Option<&SequenceAnchor>,
) -> Result<Position, StoreError> {
    use Position::{Advance, ExactHead, Historical};
    match retained {
        None if current.sequence() == 1 && predecessor.is_none() => Ok(Advance),
        Some(head) if head.lease_digest() == current.lease_digest() => {
            match current.sequence().cmp(&head.sequence()) {
                std::cmp::Ordering::Less => Ok(Historical),
                std::cmp::Ordering::Equal if current == head => Ok(ExactHead),
                std::cmp::Ordering::Greater
                    if head.sequence().checked_add(1) == Some(current.sequence())
                        && predecessor == Some(head.submission_digest()) =>
                {
                    Ok(Advance)
                }
                _ => Err(conflict_evidence::sequence()),
            }
        }
        _ => Err(conflict_evidence::sequence()),
    }
}
