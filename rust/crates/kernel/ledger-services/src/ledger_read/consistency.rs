//! An opening position and the movements after it are added only when both were read at one cut. Read at two, they are not added.

use crate::foundation::ServiceError;

pub fn same_cut(opening_cut: Option<u64>, movements_cut: Option<u64>) -> Result<(), ServiceError> {
    match (opening_cut, movements_cut) {
        (Some(one), Some(two)) if one == two => Ok(()),
        _ => Err(ServiceError::IncompatibleCut),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opening_and_movements_of_two_cuts_are_not_added() {
        assert!(same_cut(Some(3), Some(3)).is_ok());
        assert_eq!(
            same_cut(Some(3), Some(4)),
            Err(ServiceError::IncompatibleCut)
        );
        assert!(same_cut(None, Some(4)).is_err());
    }
}
