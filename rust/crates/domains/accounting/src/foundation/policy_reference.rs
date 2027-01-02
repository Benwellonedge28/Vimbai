//! Policy references: a decision is bound to an approved, dated Accounting policy edition, never to a label the caller
//! supplies.

pub struct PolicyRef {
    pub policy: String,
    pub edition: u32,
    pub approved_on: String,
}

pub fn bind(
    registered: &[(&str, u32, &str)],
    policy: &str,
    edition: u32,
    _caller_label: &str,
) -> Result<PolicyRef, String> {
    registered
        .iter()
        .find(|(id, held, _)| *id == policy && *held == edition)
        .map(|(id, held, on)| PolicyRef {
            policy: (*id).into(),
            edition: *held,
            approved_on: (*on).into(),
        })
        .ok_or_else(|| format!("{policy} edition {edition} is not an approved policy."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_registered_editions_bind() {
        let registered = [("rev", 2, "2026-11-01")];
        assert_eq!(
            bind(&registered, "rev", 2, "IFRS 15").unwrap().approved_on,
            "2026-11-01"
        );
        assert!(bind(&registered, "rev", 3, "IFRS 15").is_err());
    }
}
