//! The isolation a store must give each kind of work. Posting needs a serial order on the Book's tip; reading a report needs a snapshot
//! that does not change underneath it.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Isolation {
    Snapshot,
    Serializable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Posting,
    Report,
}

pub fn required(work: Work) -> Isolation {
    match work {
        Work::Posting => Isolation::Serializable,
        Work::Report => Isolation::Snapshot,
    }
}

pub fn enough(given: Isolation, work: Work) -> bool {
    given >= required(work)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posting_needs_serial_order_and_a_report_needs_a_steady_snapshot() {
        assert!(enough(Isolation::Serializable, Work::Posting));
        assert!(!enough(Isolation::Snapshot, Work::Posting));
        assert!(enough(Isolation::Snapshot, Work::Report));
    }
}
