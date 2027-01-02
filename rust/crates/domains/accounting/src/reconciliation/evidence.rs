//! Match evidence: each join keeps both sources' identities, the effective date and why they were matched. Private
//! contents are referenced, not copied.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Join {
    pub left: String,
    pub right: String,
    pub effective_on: String,
    pub reason: String,
}

pub fn record(left: &str, right: &str, effective_on: &str, reason: &str) -> Result<Join, String> {
    if reason.trim().is_empty() {
        return Err("A match records why it was made.".into());
    }
    Ok(Join {
        left: left.into(),
        right: right.into(),
        effective_on: effective_on.into(),
        reason: reason.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_match_keeps_its_reason() {
        assert!(record("stmt-4", "je-12", "2027-01-20", "same reference and amount").is_ok());
        assert!(record("stmt-4", "je-12", "2027-01-20", "").is_err());
    }
}
