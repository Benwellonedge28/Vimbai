//! One edition: when it was published and the first period it applies to.

use vimbai_common::temporal::CivilDate;

use crate::identity::EditionId;
use crate::StandardsError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandardEdition {
    pub id: EditionId,
    /// The day its publisher issued it, when the source says. Published is not applicable.
    pub published: Option<CivilDate>,
    /// It applies to periods that begin on or after this day.
    pub applies_from: CivilDate,
    /// Where these facts come from.
    pub source: String,
}

impl StandardEdition {
    pub fn new(
        id: EditionId,
        published: Option<CivilDate>,
        applies_from: CivilDate,
        source: &str,
    ) -> Result<Self, StandardsError> {
        if source.trim().is_empty() {
            return Err(StandardsError::Definition(format!(
                "the edition {id} says nothing of where its dates come from"
            )));
        }
        if published.is_some_and(|day| day > applies_from) {
            return Err(StandardsError::Definition(format!(
                "the edition {id} would apply before it was published"
            )));
        }
        Ok(Self {
            id,
            published,
            applies_from,
            source: source.trim().to_owned(),
        })
    }
}
