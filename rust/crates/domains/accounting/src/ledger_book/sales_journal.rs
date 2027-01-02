//! The sales journal: a sale is recognised from performance facts and the owner's decision, not from a convenient "paid"
//! status.

pub fn recognised(performance_evidence: bool, owner_decision: bool, _marked_paid: bool) -> bool {
    performance_evidence && owner_decision
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paid_is_not_performed() {
        assert!(!recognised(false, true, true));
        assert!(recognised(true, true, false));
    }
}
