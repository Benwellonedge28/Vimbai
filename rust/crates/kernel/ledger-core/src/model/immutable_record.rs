//! A committed record is never changed. A correction is a new record with its own id that names the one it succeeds; the original stays
//! as it was. A draft may be edited; a committed edition may not.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordState {
    Draft,
    Committed,
    Correction { succeeds: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub id: String,
    pub state: RecordState,
}

impl Record {
    /// Editing in place is allowed only for a draft.
    pub fn edit_in_place(&self) -> Result<(), LedgerError> {
        match self.state {
            RecordState::Draft => Ok(()),
            _ => Err(LedgerError::DuplicateEntry {
                entry: self.id.clone(),
            }),
        }
    }

    /// A correction to a committed record: a new record, never the same id.
    pub fn corrected_by(&self, new_id: &str) -> Result<Record, LedgerError> {
        if new_id == self.id || self.state == RecordState::Draft {
            return Err(LedgerError::UnknownOriginal {
                entry: self.id.clone(),
            });
        }
        Ok(Record {
            id: new_id.to_owned(),
            state: RecordState::Correction {
                succeeds: self.id.clone(),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_committed_record_is_corrected_by_a_new_one_and_never_edited() {
        let original = Record {
            id: "r1".into(),
            state: RecordState::Committed,
        };
        assert!(original.edit_in_place().is_err());
        let fix = original.corrected_by("r2").unwrap();
        assert_eq!(
            fix.state,
            RecordState::Correction {
                succeeds: "r1".into()
            }
        );
        assert!(original.corrected_by("r1").is_err());
        assert!(Record {
            id: "d".into(),
            state: RecordState::Draft
        }
        .edit_in_place()
        .is_ok());
    }
}
