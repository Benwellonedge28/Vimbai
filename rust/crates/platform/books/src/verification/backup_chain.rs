//! Checking a chain of backups: each incremental backup starts where the one before it ended, with no gap.

use super::Check;

pub fn check(chain: &[(i64, i64)]) -> Check {
    match chain.windows(2).position(|pair| pair[1].0 != pair[0].1) {
        None if !chain.is_empty() => Check {
            name: "backup_chain",
            passed: true,
            detail: String::new(),
        },
        None => Check {
            name: "backup_chain",
            passed: false,
            detail: "There are no backups.".into(),
        },
        Some(at) => Check {
            name: "backup_chain",
            passed: false,
            detail: format!("There is a gap after backup {}.", at + 1),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_in_the_chain_fails() {
        assert!(check(&[(0, 10), (10, 25)]).passed);
        assert!(!check(&[(0, 10), (12, 25)]).passed);
    }
}
