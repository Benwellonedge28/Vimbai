//! What a failed check found, each finding with the rule that found it, the records it concerns and who may act on it. A finding
//! starts nothing: no approval, repair or reposting.

pub mod affected_records;
pub mod classification;
pub mod evidence;
pub mod finding;
pub mod remediation_reference;
pub mod severity;
