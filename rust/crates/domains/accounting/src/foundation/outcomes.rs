//! Outcomes: prepared, rejected, submitted, posted, pending and unknown are distinct. Nothing is promoted to a later
//! outcome on screen without the evidence it needs.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Prepared,
    Rejected,
    Submitted,
    Posted,
    Pending,
    Unknown,
}

pub fn promote(current: Outcome, to: Outcome, receipt: bool) -> Outcome {
    match (current, to) {
        (_, Outcome::Posted) if !receipt => current,
        (Outcome::Posted | Outcome::Rejected, _) => current,
        _ => to,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posted_needs_a_receipt() {
        assert_eq!(
            promote(Outcome::Submitted, Outcome::Posted, false),
            Outcome::Submitted
        );
        assert_eq!(
            promote(Outcome::Submitted, Outcome::Posted, true),
            Outcome::Posted
        );
        assert_eq!(
            promote(Outcome::Posted, Outcome::Unknown, true),
            Outcome::Posted
        );
    }
}
