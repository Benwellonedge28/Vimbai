//! An obligation, kept apart from an estimate of it and from its settlement, each on its own evidence.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObligationState {
    Estimated,
    Enforceable,
    Settled,
}

pub fn state(enforceable_evidence: bool, settlement_evidence: bool) -> ObligationState {
    match (enforceable_evidence, settlement_evidence) {
        (_, true) => ObligationState::Settled,
        (true, false) => ObligationState::Enforceable,
        (false, false) => ObligationState::Estimated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_estimate_is_not_an_obligation() {
        assert_eq!(state(false, false), ObligationState::Estimated);
        assert_eq!(state(true, false), ObligationState::Enforceable);
    }
}
