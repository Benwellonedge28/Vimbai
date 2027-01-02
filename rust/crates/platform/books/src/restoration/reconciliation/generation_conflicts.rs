//! A restore never winds the live generation back or revives an old writer; it needs a fresh generation, gated like any
//! other.

use crate::errors::BookError;

pub fn generation_for_restore(live: u64, requested: u64) -> Result<u64, BookError> {
    if requested <= live {
        Err(BookError::Conflict(format!(
            "A restore cannot take the Book back to generation {requested}; it is at {live}."
        )))
    } else {
        Ok(requested)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_live_generation_is_never_rewound() {
        assert!(generation_for_restore(5, 4).is_err());
        assert!(generation_for_restore(5, 5).is_err());
        assert_eq!(generation_for_restore(5, 6).unwrap(), 6);
    }
}
