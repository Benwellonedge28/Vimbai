//! The ledger a Book keeps, as the accounting owner holds it. Books binds to one Book and edition of the ledger and
//! keeps planned, applied and interrupted postings apart; it never posts on the ledger's behalf.

use super::{Binding, Outcome, Stage};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerState {
    pub binding: Binding,
    pub stage: Stage,
    pub last_sequence: i64,
}

pub trait LedgerProvider {
    fn state(&self, binding: &Binding) -> Outcome<LedgerState>;
}

/// The sequence Books may rely on: only an applied ledger state of the edition asked about.
pub fn applied_sequence<P: LedgerProvider + ?Sized>(
    provider: &P,
    binding: &Binding,
) -> Option<i64> {
    match provider.state(binding).qualified() {
        Some(state) if state.binding == *binding && state.stage == Stage::Applied => {
            Some(state.last_sequence)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    struct At(Stage);
    impl LedgerProvider for At {
        fn state(&self, binding: &Binding) -> Outcome<LedgerState> {
            Outcome::Qualified(LedgerState {
                binding: binding.clone(),
                stage: self.0,
                last_sequence: 12,
            })
        }
    }

    #[test]
    fn a_planned_or_interrupted_ledger_is_not_relied_on() {
        let binding = Binding::new(&BookId::parse("b").unwrap(), 1);
        assert_eq!(applied_sequence(&At(Stage::Applied), &binding), Some(12));
        assert_eq!(applied_sequence(&At(Stage::Planned), &binding), None);
        assert_eq!(applied_sequence(&At(Stage::Interrupted), &binding), None);
    }
}
