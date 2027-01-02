//! When it was seen and when it was written down.

use vimbai_common::temporal::CivilDate;

use crate::EventError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnowledgeTime {
    /// The day someone saw it happen, when that is known.
    pub observed_on: Option<CivilDate>,
    /// The day it was written down. A reader on an earlier day never sees it.
    pub recorded_on: CivilDate,
}

impl KnowledgeTime {
    pub fn new(observed_on: Option<CivilDate>, recorded_on: CivilDate) -> Result<Self, EventError> {
        if observed_on.is_some_and(|seen| seen > recorded_on) {
            return Err(EventError::Definition(
                "an event is not written down before it is seen".to_owned(),
            ));
        }
        Ok(Self {
            observed_on,
            recorded_on,
        })
    }
}
