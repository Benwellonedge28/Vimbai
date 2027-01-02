//! The point a sync exchange is cut at: a Book, its generation and the last sequence included.

use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncCheckpoint {
    pub book: String,
    pub generation: u64,
    pub through_sequence: i64,
}

/// The next checkpoint. Sequences only move forward within a generation.
pub fn advance(from: &SyncCheckpoint, to_sequence: i64) -> Result<SyncCheckpoint, BookError> {
    if to_sequence < from.through_sequence {
        return Err(BookError::Conflict(
            "A checkpoint does not move backwards.".into(),
        ));
    }
    Ok(SyncCheckpoint {
        through_sequence: to_sequence,
        ..from.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkpoints_only_move_forward() {
        let at = SyncCheckpoint {
            book: "b".into(),
            generation: 1,
            through_sequence: 10,
        };
        assert_eq!(advance(&at, 12).unwrap().through_sequence, 12);
        assert!(advance(&at, 9).is_err());
    }
}
