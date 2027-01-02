//! A reconciliation is called reconciled only when every check passed; otherwise the checks that failed are named.

pub fn reconciled(checks: &[(&'static str, bool)]) -> Result<(), Vec<&'static str>> {
    let failed: Vec<&'static str> = checks
        .iter()
        .filter(|(_, passed)| !passed)
        .map(|(name, _)| *name)
        .collect();
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed)
    }
}
