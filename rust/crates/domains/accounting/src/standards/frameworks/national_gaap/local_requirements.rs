//! Local requirements: resolved from the locally sourced edition for the effective jurisdiction. A global framework does
//! not quietly stand in for a local requirement that is missing.

pub fn resolve<'a>(
    local: &'a [(&str, &str)],
    jurisdiction: &str,
    requirement: &str,
) -> Result<&'a str, String> {
    local
        .iter()
        .find(|(held_jurisdiction, id)| {
            *held_jurisdiction == jurisdiction && id.starts_with(requirement)
        })
        .map(|(_, id)| *id)
        .ok_or_else(|| format!("{jurisdiction} has no local {requirement} requirement loaded."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_local_requirement_stays_missing() {
        let local = [("PT", "saft-export")];
        assert_eq!(resolve(&local, "PT", "saft").unwrap(), "saft-export");
        assert!(resolve(&local, "MZ", "saft").is_err());
    }
}
