//! When the ledger recorded something: its position in the Book's stream, in an epoch, with the clock time kept beside it. Order is by
//! position; two clocks can disagree, positions cannot.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RecordedAt {
    pub epoch: u64,
    pub position: u64,
    /// The clock time, as ISO text; never used to order.
    pub clock: String,
}

impl RecordedAt {
    /// Whether this was recorded before `other`, by position within one epoch and by epoch across them.
    pub fn before(&self, other: &Self) -> bool {
        (self.epoch, self.position) < (other.epoch, other.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_comes_from_the_position_even_when_the_clocks_say_otherwise() {
        let first = RecordedAt {
            epoch: 1,
            position: 5,
            clock: "2027-01-01T10:00:00Z".into(),
        };
        let second = RecordedAt {
            epoch: 1,
            position: 6,
            clock: "2027-01-01T09:59:00Z".into(),
        };
        assert!(first.before(&second));
        assert!(!second.before(&first));
    }
}
