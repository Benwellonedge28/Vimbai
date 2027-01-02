//! Incomplete work: which evidence each workflow step is missing. A worker holding a lease, or a job reporting success, is
//! not a financial effect.

pub fn missing<'a>(steps: &[(&'a str, bool)], _job_reported_success: bool) -> Vec<&'a str> {
    steps
        .iter()
        .filter(|(_, evidenced)| !evidenced)
        .map(|(step, _)| *step)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_success_is_not_evidence() {
        assert_eq!(
            missing(&[("submit", true), ("receipt", false)], true),
            vec!["receipt"]
        );
    }
}
