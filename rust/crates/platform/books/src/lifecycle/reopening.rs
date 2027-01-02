//! Reopening a closed Book. It takes a current grant of the reopen capability at a version this engine knows; an
//! archive's flag saying it may be reopened is not that grant.

use crate::capabilities::availability::Availability;
use crate::errors::BookError;

pub fn reopen(capability: &Availability, _archive_says_reopenable: bool) -> Result<(), BookError> {
    match capability {
        Availability::Available => Ok(()),
        other => Err(BookError::Unauthorized(format!(
            "This Book cannot be reopened now ({}).",
            other.code().replace('_', " ")
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_archive_flag_is_not_permission() {
        assert!(reopen(&Availability::Unauthorized("viewer".into()), true).is_err());
        assert!(reopen(&Availability::Available, false).is_ok());
    }
}
