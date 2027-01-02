//! Verifying an incremental chain: every link present, in order, with no gap.

use crate::verification::backup_chain;

pub fn verified(chain: &[(i64, i64)]) -> bool {
    backup_chain::check(chain).passed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_fails_the_chain() {
        assert!(verified(&[(0, 5), (5, 9)]));
        assert!(!verified(&[(0, 5), (6, 9)]));
    }
}
