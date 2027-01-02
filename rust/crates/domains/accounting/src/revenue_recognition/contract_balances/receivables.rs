//! Receivables from contracts: need evidence of an unconditional right, and keep receipt and application as separate
//! states.

#[derive(Debug, PartialEq, Eq)]
pub struct ReceivableState {
    pub unconditional: bool,
    pub received: bool,
    pub applied: bool,
}

pub fn open(state: &ReceivableState) -> bool {
    state.unconditional && !state.applied
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn received_but_unapplied_stays_open() {
        assert!(open(&ReceivableState {
            unconditional: true,
            received: true,
            applied: false
        }));
        assert!(!open(&ReceivableState {
            unconditional: true,
            received: true,
            applied: true
        }));
    }
}
