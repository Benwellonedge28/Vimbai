//! A view read from part of the Book is graded partial.

use crate::foundation::completeness::Completeness;
use crate::foundation::results::Grade;

pub fn grade(coverage: &Completeness) -> Grade {
    match coverage {
        Completeness::Complete => Grade::Complete,
        Completeness::Partial => Grade::Partial,
        Completeness::Unknown => Grade::Unknown,
    }
}
