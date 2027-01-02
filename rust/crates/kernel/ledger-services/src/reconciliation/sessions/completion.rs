//! Finishing a session: every row placed, under the revision the caller saw.

use crate::foundation::ServiceError;
use crate::reconciliation::sessions::checkpoint::Checkpoint;

pub fn complete(
    checkpoint: &Checkpoint,
    seen_revision: u64,
    expected: &[&str],
) -> Result<u64, ServiceError> {
    if checkpoint.revision != seen_revision {
        return Err(ServiceError::Refused(
            "the reconciliation moved on since you looked".into(),
        ));
    }
    let open: Vec<&&str> = expected
        .iter()
        .filter(|id| !checkpoint.placed.iter().any(|placed| placed == *id))
        .collect();
    if !open.is_empty() {
        return Err(ServiceError::Refused(format!(
            "{} rows have no disposition yet",
            open.len()
        )));
    }
    Ok(checkpoint.revision + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_with_a_row_unplaced_or_a_stale_revision_does_not_finish() {
        let checkpoint = Checkpoint::default().advance(("2026-03-01", "2026-04-01"), &["a".into()]);
        assert!(complete(&checkpoint, 1, &["a", "b"]).is_err());
        assert!(complete(&checkpoint, 0, &["a"]).is_err());
        assert_eq!(complete(&checkpoint, 1, &["a"]).unwrap(), 2);
    }
}
