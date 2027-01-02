//! Compliance status as progress: each policy check with its edition, evidence cut and open findings. A passed check and an
//! unknown one are two findings, and nothing claims a regulator's approval.

pub use crate::queries::compliance_status::status;

#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    Passed,
    Failed,
    Unknown,
}

pub fn findings<'a>(checks: &[(&'a str, Check)]) -> Vec<(&'a str, &'static str)> {
    checks
        .iter()
        .map(|(name, check)| {
            (
                *name,
                match check {
                    Check::Passed => "passed",
                    Check::Failed => "failed",
                    Check::Unknown => "unknown",
                },
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_is_its_own_finding() {
        assert_eq!(
            findings(&[("A", Check::Passed), ("B", Check::Unknown)]),
            vec![("A", "passed"), ("B", "unknown")]
        );
        assert!(status("retention", 2, 2, 0).contains("not a certification"));
    }
}
