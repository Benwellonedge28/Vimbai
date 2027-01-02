//! Verifying a migration: the coverage inventory, the schemas, the evidence links and the configuration cut are all checked
//! before the migrated view is treated as authoritative.

pub fn verified(checks: &[(&str, bool)]) -> Result<(), Vec<String>> {
    let failing: Vec<String> = checks
        .iter()
        .filter(|(_, passed)| !passed)
        .map(|(check, _)| (*check).to_owned())
        .collect();
    if failing.is_empty() && !checks.is_empty() {
        Ok(())
    } else {
        Err(failing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_check_must_pass() {
        assert!(verified(&[
            ("coverage", true),
            ("schemas", true),
            ("links", true),
            ("cut", true)
        ])
        .is_ok());
        assert_eq!(
            verified(&[("coverage", true), ("links", false)]).unwrap_err(),
            vec!["links".to_string()]
        );
        assert!(verified(&[]).is_err());
    }
}
