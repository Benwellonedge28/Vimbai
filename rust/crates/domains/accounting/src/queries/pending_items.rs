//! Pending items: unresolved facts and exceptions, listed apart from balances verified as absent or zero.

#[derive(Debug, PartialEq, Eq)]
pub enum Item {
    Unresolved(String),
    Exception(String),
    VerifiedZero(String),
}

pub fn pending(items: &[Item]) -> usize {
    items
        .iter()
        .filter(|item| !matches!(item, Item::VerifiedZero(_)))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verified_zeroes_are_not_pending() {
        assert_eq!(
            pending(&[
                Item::Unresolved("a".into()),
                Item::Exception("b".into()),
                Item::VerifiedZero("c".into())
            ]),
            2
        );
    }
}
