//! Unlocking a protected container: its content becomes readable only with the provider's qualified answer for this
//! exact container edition. Without one, nothing is released.

use crate::contracts::Outcome;
use crate::errors::BookError;

pub fn unlock<'a>(
    content: &'a [u8],
    container_edition: u32,
    provider: &Outcome<u32>,
) -> Result<&'a [u8], BookError> {
    match provider {
        Outcome::Qualified(edition) if *edition == container_edition => Ok(content),
        Outcome::Qualified(_) => Err(BookError::Unauthorized(
            "The unlock answer is for another edition of this container.".into(),
        )),
        Outcome::Unavailable(why) => Err(BookError::CapabilityUnavailable(why.clone())),
        _ => Err(BookError::Unauthorized(
            "This container cannot be unlocked.".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_released_without_the_right_answer() {
        assert!(unlock(b"x", 2, &Outcome::Qualified(2)).is_ok());
        assert!(unlock(b"x", 2, &Outcome::Qualified(1)).is_err());
        assert!(unlock(b"x", 2, &Outcome::Unresolved("no".into())).is_err());
    }
}
