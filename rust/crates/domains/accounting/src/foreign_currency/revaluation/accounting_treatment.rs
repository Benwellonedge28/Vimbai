//! Where a revaluation difference goes: the authorised account and period are decided before posting. It is never netted
//! against a settlement difference without approval.

pub fn destination(
    policy_account: Option<&str>,
    period: &str,
    net_with_settlement_approved: bool,
    netting_requested: bool,
) -> Result<(String, String), String> {
    if netting_requested && !net_with_settlement_approved {
        return Err("Netting against a settlement difference has not been approved.".into());
    }
    let account = policy_account.ok_or("No account is authorised for revaluation differences.")?;
    Ok((account.into(), period.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn netting_needs_approval() {
        assert!(destination(Some("fx-unrealised"), "2027-01", false, true).is_err());
        assert_eq!(
            destination(Some("fx-unrealised"), "2027-01", false, false)
                .unwrap()
                .0,
            "fx-unrealised"
        );
    }
}
