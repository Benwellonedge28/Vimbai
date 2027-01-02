//! The backups needed to reach a cut: the full backup and then each increment up to it, with none missing.

use crate::errors::BookError;

/// Given (start, end) ranges ordered by start, the ones that reach `target` from zero.
pub fn resolve(backups: &[(i64, i64)], target: i64) -> Result<Vec<(i64, i64)>, BookError> {
    let mut reached = 0;
    let mut chain = Vec::new();
    while reached < target {
        let next = backups
            .iter()
            .find(|(start, end)| *start == reached && *end > reached);
        match next {
            Some(link) => {
                chain.push(*link);
                reached = link.1;
            }
            None => {
                return Err(BookError::IncompleteEvidence(format!(
                    "No backup continues from {reached}."
                )))
            }
        }
    }
    if reached != target {
        return Err(BookError::Conflict(format!(
            "The backups pass {target} without stopping at it."
        )));
    }
    Ok(chain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_before_the_target_is_named() {
        assert_eq!(resolve(&[(0, 10), (10, 20)], 20).unwrap().len(), 2);
        assert!(resolve(&[(0, 10), (12, 20)], 20).is_err());
        assert!(resolve(&[(0, 10), (10, 25)], 20).is_err());
    }
}
