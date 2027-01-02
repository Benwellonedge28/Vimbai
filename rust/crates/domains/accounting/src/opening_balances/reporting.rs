//! Reporting the opening: readiness, verified amounts and the scopes still incomplete, with what the old system asserted
//! kept apart from the position the ledger confirmed.

pub struct Report {
    pub verified_accounts: usize,
    pub asserted_only: usize,
    pub incomplete_scopes: Vec<String>,
}

pub fn headline(report: &Report) -> String {
    format!(
        "{} verified, {} from the old system only, {} scopes incomplete",
        report.verified_accounts,
        report.asserted_only,
        report.incomplete_scopes.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asserted_and_verified_are_counted_apart() {
        let report = Report {
            verified_accounts: 40,
            asserted_only: 3,
            incomplete_scopes: vec!["payroll".into()],
        };
        assert_eq!(
            headline(&report),
            "40 verified, 3 from the old system only, 1 scopes incomplete"
        );
    }
}
