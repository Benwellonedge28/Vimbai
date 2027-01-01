//! A Merkle root is only meaningful with the number of leaves it covers, the Book it is for and the profile it was built under. A root
//! given without its size is not accepted, and two roots are compared only under one profile and Book.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

pub const PROFILE: &str = "rfc6962-sha256";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MerkleRoot {
    pub scope: LedgerScope,
    pub size: u64,
    pub profile: String,
    pub digest: [u8; 32],
}

impl MerkleRoot {
    pub fn new(
        scope: LedgerScope,
        size: Option<u64>,
        profile: &str,
        digest: [u8; 32],
    ) -> Result<Self, LedgerError> {
        let size = size.ok_or(LedgerError::Unreadable {
            what: "the number of leaves a root covers",
            said: String::new(),
        })?;
        if profile != PROFILE {
            return Err(LedgerError::UnsupportedVersion(profile.to_owned()));
        }
        Ok(Self {
            scope,
            size,
            profile: profile.to_owned(),
            digest,
        })
    }

    pub fn same_as(&self, other: &Self) -> Result<bool, LedgerError> {
        self.scope.require(&other.scope)?;
        Ok(self.size == other.size && self.digest == other.digest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::BookId;

    #[test]
    fn a_root_needs_its_size_and_a_known_profile_and_compares_only_within_one_book() {
        let book = |id: &str| LedgerScope::book(BookId::new(id).unwrap());
        assert!(MerkleRoot::new(book("b"), None, PROFILE, [0; 32]).is_err());
        assert!(MerkleRoot::new(book("b"), Some(3), "sha1-tree", [0; 32]).is_err());
        let one = MerkleRoot::new(book("b"), Some(3), PROFILE, [7; 32]).unwrap();
        let other_size = MerkleRoot::new(book("b"), Some(4), PROFILE, [7; 32]).unwrap();
        assert_eq!(one.same_as(&other_size), Ok(false));
        assert!(one
            .same_as(&MerkleRoot::new(book("c"), Some(3), PROFILE, [7; 32]).unwrap())
            .is_err());
    }
}
