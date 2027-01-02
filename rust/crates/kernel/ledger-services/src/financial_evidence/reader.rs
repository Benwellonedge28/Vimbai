//! Reading the evidence a caller may see, stopping when asked to; a stopped read is never reported complete.

use crate::financial_evidence::evidence_manifest::Manifest;
use crate::foundation::completeness::Completeness;

pub fn read(
    manifest: &Manifest,
    may_see: impl Fn(&str) -> bool,
    stop: impl Fn() -> bool,
) -> (Manifest, Completeness) {
    let mut seen = Manifest {
        edition: manifest.edition,
        held: Vec::new(),
        unavailable: manifest.unavailable.clone(),
    };
    for (reference, kind) in &manifest.held {
        if stop() {
            return (seen, Completeness::Partial);
        }
        if may_see(&reference.id) {
            seen.held.push((reference.clone(), kind.clone()));
        } else {
            seen.unavailable.push(reference.id.clone());
        }
    }
    let completeness = if seen.unavailable.is_empty() {
        Completeness::Complete
    } else {
        Completeness::Partial
    };
    (seen, completeness)
}
