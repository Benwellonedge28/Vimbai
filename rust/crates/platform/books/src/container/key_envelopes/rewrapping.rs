//! Replacing an envelope, as when a member leaves. The proposal keeps the original and the successor editions; until
//! the key owner qualifies the successor, it is unqualified and the original stays as it was in history.

use crate::contracts::Outcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewrap {
    pub original_edition: u32,
    pub successor_edition: u32,
    pub owner_result: Outcome<String>,
}

pub fn successor_in_effect(rewrap: &Rewrap) -> bool {
    rewrap.successor_edition > rewrap.original_edition && rewrap.owner_result.is_qualified()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_successor_without_the_owner_is_not_in_effect() {
        let rewrap = Rewrap {
            original_edition: 1,
            successor_edition: 2,
            owner_result: Outcome::Unavailable("keys down".into()),
        };
        assert!(!successor_in_effect(&rewrap));
        assert!(successor_in_effect(&Rewrap {
            owner_result: Outcome::Qualified("keyref:2".into()),
            ..rewrap
        }));
    }
}
