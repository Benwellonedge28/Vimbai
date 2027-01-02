//! Contractual reporting: the accepted criteria of a contract, with its parties and dates versioned. It never overrides
//! an authoritative obligation that otherwise applies.

pub fn criteria_apply(
    contract_version: u32,
    accepted_version: u32,
    conflicts_with_statute: bool,
) -> Result<(), String> {
    if contract_version != accepted_version {
        return Err(format!(
            "Contract version {contract_version} is not the accepted version {accepted_version}."
        ));
    }
    if conflicts_with_statute {
        return Err("The contract cannot override a statutory requirement.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contract_does_not_override_the_law() {
        assert!(criteria_apply(2, 2, false).is_ok());
        assert!(criteria_apply(2, 2, true).is_err());
        assert!(criteria_apply(1, 2, false).is_err());
    }
}
