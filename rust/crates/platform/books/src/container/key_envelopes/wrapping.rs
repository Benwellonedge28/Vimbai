//! Wrapping the package key for a slot is the key owner's work. Books records the owner's result and the exact package
//! and slot it is for; an input that has not been through the owner is not a wrapped key.

use super::key_reference::{is_reference, KeyReference};
use crate::contracts::Outcome;
use crate::errors::BookError;

pub fn record(
    package: &str,
    slot: &str,
    owner_result: &Outcome<KeyReference>,
) -> Result<(String, String, KeyReference), BookError> {
    match owner_result {
        Outcome::Qualified(reference) if is_reference(&reference.reference) => {
            Ok((package.to_owned(), slot.to_owned(), reference.clone()))
        }
        Outcome::Qualified(_) => Err(BookError::InvalidDescriptor(
            "The key owner's answer is not a reference.".into(),
        )),
        Outcome::Unavailable(why) => Err(BookError::CapabilityUnavailable(why.clone())),
        Outcome::Unqualified(why) | Outcome::Unresolved(why) => {
            Err(BookError::IncompleteEvidence(why.clone()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owners_qualified_reference_is_recorded() {
        let good = KeyReference {
            owner: "security".into(),
            reference: "keyref:a".into(),
            edition: 1,
        };
        assert!(record("p", "rudo", &Outcome::Qualified(good.clone())).is_ok());
        assert!(record("p", "rudo", &Outcome::Unqualified("requested".into())).is_err());
        let raw = KeyReference {
            reference: "rawbytes".into(),
            ..good
        };
        assert!(record("p", "rudo", &Outcome::Qualified(raw)).is_err());
    }
}
