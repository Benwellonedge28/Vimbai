//! Close readiness: built from capabilities and evidence, with every blocker named. Having no local error is not
//! permission to close.

pub fn readiness(evidence: &[(&str, bool)]) -> Result<(), Vec<String>> {
    let blockers: Vec<String> = evidence
        .iter()
        .filter(|(_, met)| !met)
        .map(|(name, _)| (*name).to_owned())
        .collect();
    if evidence.is_empty() {
        return Err(vec!["no readiness evidence".into()]);
    }
    if blockers.is_empty() {
        Ok(())
    } else {
        Err(blockers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_evidence_is_not_ready() {
        assert!(readiness(&[]).is_err());
        assert_eq!(
            readiness(&[("bank reconciled", true), ("payroll posted", false)]).unwrap_err(),
            vec!["payroll posted".to_string()]
        );
    }
}
