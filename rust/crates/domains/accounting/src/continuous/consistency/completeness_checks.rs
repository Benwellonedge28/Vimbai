//! Completeness checks: the expected producer manifest is compared with the evidence seen, source by source and cutoff by
//! cutoff. Equal counts prove nothing.

pub fn compare<'a>(
    manifest: &[(&'a str, &'a str)],
    observed: &[(&str, &str)],
) -> Vec<(&'a str, &'a str)> {
    manifest
        .iter()
        .filter(|expected| !observed.contains(expected))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_counts_can_hide_a_gap() {
        let manifest = [("sales", "2027-01"), ("payroll", "2027-01")];
        let observed = [("sales", "2027-01"), ("sales", "2026-12")];
        assert_eq!(compare(&manifest, &observed), vec![("payroll", "2027-01")]);
    }
}
