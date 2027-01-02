//! A value kept at revisions: an amendment names the revision it was made against, and every earlier revision stays
//! readable for inspection and rollback.

use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revisioned<T> {
    revisions: Vec<T>,
}

impl<T: Clone> Revisioned<T> {
    pub fn first(value: T) -> Self {
        Revisioned {
            revisions: vec![value],
        }
    }

    /// The current revision number, counted from 1.
    pub fn revision(&self) -> u32 {
        u32::try_from(self.revisions.len()).unwrap_or(u32::MAX)
    }

    pub fn current(&self) -> &T {
        self.revisions
            .last()
            .expect("a revisioned value always has its first revision")
    }

    /// The value as it was at a revision, if that revision exists.
    pub fn at(&self, revision: u32) -> Option<&T> {
        let index = usize::try_from(revision).ok()?.checked_sub(1)?;
        self.revisions.get(index)
    }

    /// Amend the value. Refused when it was read at an older revision than the current one.
    pub fn amend(&mut self, expected: u32, value: T) -> Result<u32, BookError> {
        if expected != self.revision() {
            return Err(BookError::Conflict(format!(
                "This was changed since revision {expected}; it is at {} now.",
                self.revision()
            )));
        }
        self.revisions.push(value);
        Ok(self.revision())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_amendment_needs_the_current_revision_and_the_old_one_stays_readable() {
        let mut name = Revisioned::first("The Stall".to_string());
        assert_eq!(name.amend(1, "Moyo Hardware".into()).unwrap(), 2);
        assert!(matches!(
            name.amend(1, "Late".into()),
            Err(BookError::Conflict(_))
        ));
        assert_eq!(name.at(1).unwrap(), "The Stall");
        assert_eq!(name.current(), "Moyo Hardware");
        assert_eq!(name.at(3), None);
    }
}
