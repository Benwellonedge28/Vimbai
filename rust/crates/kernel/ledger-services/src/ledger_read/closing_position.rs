//! Where an account closed: its opening and its movements, when every movement was read. Over a gap there is no closing position.

use vimbai_common::Money;

pub fn closing(running: &[Option<Money>], opening: &Money) -> Option<Money> {
    if running.iter().any(Option::is_none) {
        return None;
    }
    Some(
        running
            .last()
            .cloned()
            .flatten()
            .unwrap_or_else(|| opening.clone()),
    )
}
