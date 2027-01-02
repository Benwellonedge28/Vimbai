//! Making a suspended or closed Book active again: current authority, and no older generation taking over from a newer
//! one. Who may read its history is unchanged.

use super::activation::{self, Checks};
use crate::errors::BookError;

pub fn reactivate(checks: &Checks, authorised_now: bool) -> Result<(), BookError> {
    if !authorised_now {
        return Err(BookError::Unauthorized(
            "Reactivating a Book needs current authority.".into(),
        ));
    }
    activation::activate(checks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_generation_cannot_take_over() {
        let checks = Checks {
            member_now: true,
            descriptor_supported: true,
            generation: 1,
            latest_generation: 2,
            from_archive_only: false,
        };
        assert!(reactivate(&checks, true).is_err());
        assert!(reactivate(
            &Checks {
                generation: 2,
                ..checks
            },
            false
        )
        .is_err());
    }
}
