//! Checking a proposed relation: both Books named by id and both exist. A relation drawn from similar names or
//! histories is refused.

use crate::errors::BookError;

pub fn check(from_exists: bool, to_exists: bool, matched_by_id: bool) -> Result<(), BookError> {
    if !matched_by_id {
        return Err(BookError::InvalidDescriptor(
            "A relation names both Books by id, not by name or likeness.".into(),
        ));
    }
    if !from_exists || !to_exists {
        return Err(BookError::InvalidDescriptor(
            "A relation names Books that exist.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relation_by_likeness_is_refused() {
        assert!(check(true, true, false).is_err());
        assert!(check(true, true, true).is_ok());
    }
}
