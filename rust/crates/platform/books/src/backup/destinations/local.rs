//! A destination on this device. "The workspace cannot be reached" and "configured, but nothing backed up yet" are
//! different answers.

use super::Destination;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalState {
    Unavailable,
    Empty,
    HasBackups(usize),
}

pub fn state(destination: Option<&Destination>, reachable: bool) -> LocalState {
    match (destination, reachable) {
        (_, false) | (None, _) => LocalState::Unavailable,
        (Some(one), true) if one.holds_a_backup() => LocalState::HasBackups(one.backups_written),
        (Some(_), true) => LocalState::Empty,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreachable_and_empty_are_different() {
        let configured = Destination {
            id: "local".into(),
            kind: "local",
            edition: 1,
            backups_written: 0,
        };
        assert_eq!(state(Some(&configured), false), LocalState::Unavailable);
        assert_eq!(state(Some(&configured), true), LocalState::Empty);
    }
}
