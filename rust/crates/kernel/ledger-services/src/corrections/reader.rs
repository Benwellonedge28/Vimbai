//! An entry's corrections as recorded by a cut. A correction that names an entry the caller cannot find is reported as dangling,
//! never read as no correction.

use crate::corrections::correction_reference::CorrectionRef;

pub fn of_entry<'a>(original: &str, corrections: &'a [CorrectionRef]) -> Vec<&'a CorrectionRef> {
    corrections
        .iter()
        .filter(|correction| correction.original == original)
        .collect()
}

pub fn dangling(
    corrections: &[CorrectionRef],
    exists: impl Fn(&str) -> bool,
) -> Vec<&CorrectionRef> {
    corrections
        .iter()
        .filter(|correction| !exists(&correction.original))
        .collect()
}
