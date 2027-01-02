//! Whether a report covered every member asked for; a read that stopped at the old limit stays limited.

use crate::control_accounts::errors::reader::Coverage;
use crate::foundation::completeness::{Completeness, CoverageReport};

pub fn of(asked: &[&str], reported: &[&str], breaks: &Coverage) -> Completeness {
    let members = CoverageReport::compare(Some(asked), reported).completeness;
    if members == Completeness::Complete && *breaks == Coverage::All {
        Completeness::Complete
    } else {
        Completeness::Partial
    }
}
