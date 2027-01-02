//! Days past due: from the explicit cutoff and the due date, never from when the job ran. The same due date and cutoff give
//! the same age on any day.

use vimbai_common::dates::days_between;

pub fn days_past_due(cutoff: &str, due: &str) -> Result<i64, String> {
    days_between(cutoff, due).ok_or_else(|| "A date could not be read.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_depends_only_on_the_cutoff() {
        assert_eq!(days_past_due("2027-01-12", "2027-01-10").unwrap(), 2);
        assert!(days_past_due("2027-13-40", "2027-01-10").is_err());
    }
}
