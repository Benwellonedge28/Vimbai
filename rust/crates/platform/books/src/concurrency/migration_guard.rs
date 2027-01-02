//! A migration moves forward only when owners match record for record; matching counts with crossed owners leave it
//! where it was.

use std::collections::BTreeMap;

use crate::ownership::evidence;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MigrationState {
    Pending,
    Verified,
}

pub fn advance(
    state: MigrationState,
    original: &BTreeMap<String, String>,
    migrated: &BTreeMap<String, String>,
) -> MigrationState {
    if evidence::check(original, migrated).is_ok() {
        MigrationState::Verified
    } else {
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossed_owners_do_not_advance() {
        let original: BTreeMap<String, String> =
            [("a".into(), "rudo".into()), ("b".into(), "tariro".into())].into();
        let crossed: BTreeMap<String, String> =
            [("a".into(), "tariro".into()), ("b".into(), "rudo".into())].into();
        assert_eq!(
            advance(MigrationState::Pending, &original, &crossed),
            MigrationState::Pending
        );
        assert_eq!(
            advance(MigrationState::Pending, &original, &original),
            MigrationState::Verified
        );
    }
}
