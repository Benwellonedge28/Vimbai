//! Historical rebuild: immutable events are replayed in a stable order from a qualified starting point into a staging
//! copy, reconciled, and only then shown to readers.

use vimbai_common::Money;

pub struct Staged {
    pub total: Money,
    pub reconciled: bool,
}

pub fn rebuild(events: &[(u64, Money)], expected_total: &Money) -> Staged {
    let mut ordered: Vec<&(u64, Money)> = events.iter().collect();
    ordered.sort_by_key(|(sequence, _)| *sequence);
    let total = ordered
        .iter()
        .fold(Money::zero(), |sum, (_, amount)| sum.plus(amount));
    Staged {
        reconciled: &total == expected_total,
        total,
    }
}

pub fn switch_readers(staged: &Staged) -> Result<(), String> {
    if staged.reconciled {
        Ok(())
    } else {
        Err("The rebuilt copy does not reconcile, so readers stay on the old one.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readers_switch_only_after_reconciliation() {
        let money = |text: &str| Money::parse(text).unwrap();
        let staged = rebuild(&[(2, money("5")), (1, money("15"))], &money("20"));
        assert!(switch_readers(&staged).is_ok());
        assert!(switch_readers(&rebuild(&[(1, money("15"))], &money("20"))).is_err());
    }
}
