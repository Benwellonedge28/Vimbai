//! Special-purpose reporting: only explicit contracted, personal or cash-basis purposes, each showing what it leaves out
//! of any framework claim.

pub mod cash_basis;
pub mod contractual;
pub mod personal;

pub fn purpose(name: &str) -> Result<(&'static str, &'static str), String> {
    match name {
        "cash_basis" => Ok(("cash basis", "not prepared on the accrual basis")),
        "contractual" => Ok(("contractual", "prepared for the contract's parties only")),
        "personal" => Ok(("personal", "not a company or regulatory filing")),
        other => Err(format!(
            "{other} is not a special purpose this build serves."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_purpose_states_its_exclusions() {
        assert!(purpose("personal").unwrap().1.contains("not a company"));
        assert!(purpose("general").is_err());
    }
}
