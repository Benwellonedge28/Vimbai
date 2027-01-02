//! Statement validation: the accounting equation, the cash reconciliation, the links between statements and the
//! completeness of disclosures, each an independent check with its own outcome.

pub mod accounting_equation;
pub mod cash_reconciliation;
pub mod cross_statement;
pub mod disclosure_completeness;

#[derive(Debug, PartialEq, Eq)]
pub struct CheckOutcome {
    pub check: &'static str,
    pub passed: bool,
    pub detail: String,
}

/// Run every check; one failing does not hide the others.
pub fn run(checks: Vec<CheckOutcome>) -> (bool, Vec<CheckOutcome>) {
    (checks.iter().all(|check| check.passed), checks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_check_reports_on_its_own() {
        let (all, outcomes) = run(vec![
            CheckOutcome {
                check: "equation",
                passed: true,
                detail: String::new(),
            },
            CheckOutcome {
                check: "cash",
                passed: false,
                detail: "residual 5".into(),
            },
        ]);
        assert!(!all);
        assert_eq!(outcomes.len(), 2);
    }
}
