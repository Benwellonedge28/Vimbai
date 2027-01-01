//! A moved copy verified by the ids it holds, not by decoding cleanly or holding the same number of rows.

use crate::foundation::completeness::{Completeness, CoverageReport};
use crate::verification::result::Outcome;

pub fn verify(expected: &[&str], decoded: &[&str]) -> Outcome {
    let report = CoverageReport::compare(Some(expected), decoded);
    if report.completeness == Completeness::Complete {
        Outcome::Pass
    } else {
        Outcome::Fail(format!(
            "{} missing and {} unexpected",
            report.missing.len(),
            report.unexpected.len()
        ))
    }
}
