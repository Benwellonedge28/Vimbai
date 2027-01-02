//! Reconciliation proof for close: kept and checked at the exact cutoff. An unexplained difference blocks the close of what
//! it affects.

use vimbai_common::Money;

pub fn blocks(proof_cut: &str, close_cut: &str, unexplained: &Money) -> Option<String> {
    if proof_cut != close_cut {
        return Some(format!(
            "The reconciliation is at {proof_cut}, not {close_cut}."
        ));
    }
    (!unexplained.is_zero()).then(|| format!("{} is unexplained.", unexplained.to_every_place()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unexplained_difference_blocks() {
        assert!(blocks("2027-01-31", "2027-01-31", &Money::zero()).is_none());
        assert!(blocks("2027-01-31", "2027-01-31", &Money::parse("3").unwrap()).is_some());
        assert!(blocks("2027-01-30", "2027-01-31", &Money::zero()).is_some());
    }
}
