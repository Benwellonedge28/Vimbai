//! A package put on external storage. What the storage reports (which edition, whether whole) is kept apart from
//! whether it has ever been recovered from; a stored reference does not mean it can be.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stored {
    pub reference: String,
    pub edition: u32,
    pub complete: bool,
    pub recovery_tested: bool,
}

pub fn known_recoverable(stored: &Stored) -> bool {
    stored.complete && stored.recovery_tested
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_copy_is_not_known_recoverable_until_tested() {
        let stored = Stored {
            reference: "drive:123".into(),
            edition: 2,
            complete: true,
            recovery_tested: false,
        };
        assert!(!known_recoverable(&stored));
    }
}
