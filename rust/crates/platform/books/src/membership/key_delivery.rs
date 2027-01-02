//! Giving a member the Book's key. The envelope is issued by the key owner and only to a recipient Access Control
//! authorised; a key already cached on a device proves nothing about membership.

use crate::contracts::Outcome;
use crate::errors::BookError;

/// Issue a key envelope for `recipient`: only through the key owner, and only when the recipient is authorised now.
pub fn issue(recipient_authorised: bool, key_owner: &Outcome<String>) -> Result<String, BookError> {
    if !recipient_authorised {
        return Err(BookError::Unauthorized(
            "The recipient is not a current member of this Book.".into(),
        ));
    }
    key_owner.qualified().cloned().ok_or_else(|| {
        BookError::CapabilityUnavailable("The key owner did not issue an envelope.".into())
    })
}

/// Whether a key found on a device shows the person is a member. It never does.
pub fn cached_key_shows_membership(_cached: bool) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_go_only_to_authorised_members_through_their_owner() {
        let envelope = Outcome::Qualified("env-1".to_string());
        assert_eq!(issue(true, &envelope).unwrap(), "env-1");
        assert!(issue(false, &envelope).is_err());
        assert!(issue(true, &Outcome::Unavailable("keys offline".into())).is_err());
        assert!(!cached_key_shows_membership(true));
    }
}
