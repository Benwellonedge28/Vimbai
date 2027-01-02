//! The answer to "what is this classified as".

use vimbai_common::temporal::CivilDate;

use crate::assignments::{AssignmentMethod, ClassificationAssignment, SubjectReference};
use crate::identity::SchemeId;
use crate::registry::ClassificationReference;

/// Unclassified, suggested and settled are kept apart. A suggestion is never reported as a settled category.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClassificationResult {
    Resolved(ClassificationReference),
    /// The subject is in several categories of the scheme on the day. None is chosen.
    Multiple(Vec<ClassificationReference>),
    /// Only suggestions are held for the day.
    Suggested(Vec<ClassificationReference>),
    /// Nothing places the subject in the scheme on the day.
    Unclassified,
}

impl ClassificationResult {
    pub fn outcome(&self) -> &'static str {
        match self {
            Self::Resolved(_) => "resolved",
            Self::Multiple(_) => "multiple",
            Self::Suggested(_) => "suggested",
            Self::Unclassified => "unclassified",
        }
    }
}

/// What the subject is classified as in a scheme on a day, from the assignments given.
pub fn classify(
    assignments: &[ClassificationAssignment],
    subject: &SubjectReference,
    scheme: &SchemeId,
    day: CivilDate,
) -> ClassificationResult {
    let on_day = |suggested: bool| -> Vec<ClassificationReference> {
        let mut found: Vec<ClassificationReference> = assignments
            .iter()
            .filter(|one| {
                &one.subject == subject
                    && one.reference.revision.scheme() == scheme
                    && one.period.includes(day)
            })
            .filter(|one| (one.method == AssignmentMethod::Suggested) == suggested)
            .map(|one| one.reference.clone())
            .collect();
        found.sort();
        found.dedup();
        found
    };
    let mut settled = on_day(false);
    match settled.len() {
        0 => match on_day(true) {
            suggested if suggested.is_empty() => ClassificationResult::Unclassified,
            suggested => ClassificationResult::Suggested(suggested),
        },
        1 => ClassificationResult::Resolved(settled.remove(0)),
        _ => ClassificationResult::Multiple(settled),
    }
}
