//! A change is accepted only against the Book's current change epoch. A restored revision or a role someone used to
//! have cannot push an older epoch over the current one.

use crate::errors::BookError;

pub fn accept(current_epoch: u64, change_epoch: u64) -> Result<(), BookError> {
    if change_epoch == current_epoch {
        Ok(())
    } else {
        Err(BookError::Conflict(format!(
            "This change was made against epoch {change_epoch}; the Book is at {current_epoch}."
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_epoch_cannot_override() {
        assert!(accept(5, 5).is_ok());
        assert!(accept(5, 4).is_err());
    }
}
