//! An inventory of a Book's records drawn from several components must say the one snapshot generation every part came
//! from. Parts from different generations are not one inventory.

use crate::errors::BookError;

pub fn common_generation(parts: &[(&str, u64)]) -> Result<u64, BookError> {
    let Some((_, first)) = parts.first() else {
        return Err(BookError::IncompleteEvidence(
            "The inventory has no parts.".into(),
        ));
    };
    match parts.iter().find(|(_, generation)| generation != first) {
        Some((component, generation)) => Err(BookError::Conflict(format!(
            "{component} is from generation {generation}, the rest from {first}."
        ))),
        None => Ok(*first),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_generations_are_refused() {
        assert_eq!(
            common_generation(&[("ledger", 4), ("documents", 4)]).unwrap(),
            4
        );
        assert!(common_generation(&[("ledger", 4), ("documents", 5)]).is_err());
    }
}
