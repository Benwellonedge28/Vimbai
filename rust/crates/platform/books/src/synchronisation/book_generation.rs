//! A Book's generation: it moves forward when the Book is restored into a new active life, and work from an older
//! generation is refused.

use crate::errors::BookError;

pub fn accept(current: u64, from: u64) -> Result<(), BookError> {
    if from == current {
        Ok(())
    } else {
        Err(BookError::Conflict(format!(
            "This change comes from generation {from}; the Book is at {current}."
        )))
    }
}

pub fn next(current: u64) -> u64 {
    current + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_from_an_older_generation_is_refused() {
        assert!(accept(3, 3).is_ok());
        assert!(accept(next(3), 3).is_err());
    }
}
