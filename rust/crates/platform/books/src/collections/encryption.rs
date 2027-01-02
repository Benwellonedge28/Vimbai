//! Whether a collection is protected: only the protection owner's qualified answer for this exact collection edition
//! says so. A label or a container's metadata does not.

use crate::contracts::Outcome;

pub fn protected(collection_edition: u32, owner: &Outcome<u32>) -> bool {
    owner.qualified() == Some(&collection_edition)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owners_answer_for_this_edition_counts() {
        assert!(protected(3, &Outcome::Qualified(3)));
        assert!(!protected(3, &Outcome::Qualified(2)));
        assert!(!protected(3, &Outcome::Unresolved("no".into())));
    }
}
