//! Making a Book active. Each time, membership is checked now, the descriptor is one this engine reads, and the Book's
//! generation is the latest; holding an archive of the Book activates nothing.

use crate::errors::BookError;

pub struct Checks {
    pub member_now: bool,
    pub descriptor_supported: bool,
    pub generation: u64,
    pub latest_generation: u64,
    /// The request came with a copy of the Book rather than from its owner.
    pub from_archive_only: bool,
}

pub fn activate(checks: &Checks) -> Result<(), BookError> {
    if checks.from_archive_only || !checks.member_now {
        return Err(BookError::Unauthorized(
            "Only a current member can activate a Book.".into(),
        ));
    }
    if !checks.descriptor_supported {
        return Err(BookError::UnsupportedEdition(
            "This Book's description is not one this version reads.".into(),
        ));
    }
    if checks.generation != checks.latest_generation {
        return Err(BookError::Conflict(
            "A newer generation of this Book is already active.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_archive_in_hand_is_not_membership() {
        let ok = Checks {
            member_now: true,
            descriptor_supported: true,
            generation: 3,
            latest_generation: 3,
            from_archive_only: false,
        };
        assert!(activate(&ok).is_ok());
        assert!(activate(&Checks {
            from_archive_only: true,
            ..ok
        })
        .is_err());
        assert!(activate(&Checks {
            generation: 2,
            member_now: true,
            descriptor_supported: true,
            latest_generation: 3,
            from_archive_only: false
        })
        .is_err());
    }
}
