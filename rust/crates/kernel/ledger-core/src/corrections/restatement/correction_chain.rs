//! Restatements of one figure form a single line: each supersedes the one before, none supersedes itself, and a restatement seen twice
//! is the same restatement, not new history.

use std::collections::BTreeSet;

use crate::foundation::errors::LedgerError;

/// `chain` is (restatement, the one it supersedes) in order, the first superseding the original.
pub fn check_chain(original: &str, chain: &[(String, String)]) -> Result<Vec<String>, LedgerError> {
    let mut seen = BTreeSet::from([original.to_owned()]);
    let mut line = Vec::new();
    let mut last = original.to_owned();
    for (this, supersedes) in chain {
        if line.last() == Some(this) && seen.contains(this) {
            continue;
        }
        if *supersedes != last || !seen.insert(this.clone()) {
            return Err(LedgerError::ChainBroken {
                sequence: line.len() as u64 + 1,
                why: format!("{this} does not follow {last}"),
            });
        }
        line.push(this.clone());
        last = this.clone();
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(this: &str, before: &str) -> (String, String) {
        (this.to_owned(), before.to_owned())
    }

    #[test]
    fn restatements_follow_in_one_line_and_a_repeat_adds_nothing() {
        assert_eq!(
            check_chain("R0", &[step("R1", "R0"), step("R2", "R1")]),
            Ok(vec!["R1".into(), "R2".into()])
        );
        assert_eq!(
            check_chain("R0", &[step("R1", "R0"), step("R1", "R0")]),
            Ok(vec!["R1".into()])
        );
        assert!(check_chain("R0", &[step("R1", "R0"), step("R2", "R0")]).is_err());
        assert!(check_chain("R0", &[step("R0", "R0")]).is_err());
    }
}
