//! A journal entry: its identity, the operation that made it, whose it is, its day and its lines in the order recorded.

use vimbai_common::temporal::CivilDate;

use crate::foundation::identifiers::{EntryId, OperationId};
use crate::foundation::scope::LedgerScope;
use crate::model::line::Line;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: EntryId,
    /// The request that made the entry. The same operation sent twice is one entry.
    pub operation: OperationId,
    pub scope: LedgerScope,
    /// The day it counts in the books. The door to posting refuses an entry without one.
    pub effective: Option<CivilDate>,
    /// When it was written down, in universal time as the caller stated it. The kernel reads no clock.
    pub recorded_at: String,
    pub description: Option<String>,
    pub reference: Option<String>,
    pub source_module: String,
    /// What the entry is, such as posted or draft, as it was when it was committed.
    pub status: String,
    /// The entry this one reverses, whole.
    pub reverses: Option<EntryId>,
    /// The revision of the Book's accounting policy the entry was checked under.
    pub policy_revision: u32,
    pub lines: Vec<Line>,
}
