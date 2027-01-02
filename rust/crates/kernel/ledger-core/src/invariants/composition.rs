//! Every mandatory check is run and judged on its own. One that passes never stands in for another, and the entry passes only when all
//! of them pass.

use crate::foundation::errors::LedgerError;

#[derive(Debug, PartialEq, Eq)]
pub struct Composed {
    pub passed: Vec<&'static str>,
    pub failed: Vec<(&'static str, LedgerError)>,
}

impl Composed {
    pub fn all_passed(&self) -> bool {
        self.failed.is_empty()
    }
}

pub fn compose(checks: Vec<(&'static str, Result<(), LedgerError>)>) -> Composed {
    let mut out = Composed {
        passed: Vec::new(),
        failed: Vec::new(),
    };
    for (name, result) in checks {
        match result {
            Ok(()) => out.passed.push(name),
            Err(why) => out.failed.push((name, why)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_balanced_entry_in_the_wrong_book_still_fails() {
        let result = compose(vec![
            ("balance", Ok(())),
            (
                "scope",
                Err(LedgerError::ScopeMismatch {
                    expected: "b".into(),
                    found: "c".into(),
                }),
            ),
        ]);
        assert!(!result.all_passed());
        assert_eq!(result.passed, vec!["balance"]);
        assert_eq!(result.failed.len(), 1);
    }
}
