//! Only facts on the committed list are written into an entry's bytes. A fact outside the list, such as a display colour, is refused
//! rather than committed by accident, so its later change cannot break a stamp.

use crate::foundation::errors::LedgerError;
use crate::model::metadata::is_committed;

pub fn check_committable(fields: &[&str]) -> Result<(), LedgerError> {
    match fields.iter().find(|one| !is_committed(one)) {
        Some(field) => Err(LedgerError::Unreadable {
            what: "a committed fact",
            said: (*field).to_owned(),
        }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_display_fact_is_never_committed() {
        assert!(check_committable(&["id", "lines", "status"]).is_ok());
        assert!(check_committable(&["id", "colour"]).is_err());
    }
}
