//! Posting the opening balances: the candidate is submitted once under its original operation, and marked effective only
//! when the owner's own receipt confirms it.

#[derive(Debug, PartialEq, Eq)]
pub enum Opening {
    Submitted,
    Effective(String),
}

pub fn confirm(submitted_operation: &str, receipt_operation: Option<&str>) -> Opening {
    match receipt_operation {
        Some(operation) if operation == submitted_operation => Opening::Effective(operation.into()),
        _ => Opening::Submitted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owners_receipt_makes_it_effective() {
        assert_eq!(confirm("open-1", None), Opening::Submitted);
        assert_eq!(confirm("open-1", Some("open-2")), Opening::Submitted);
        assert_eq!(
            confirm("open-1", Some("open-1")),
            Opening::Effective("open-1".into())
        );
    }
}
