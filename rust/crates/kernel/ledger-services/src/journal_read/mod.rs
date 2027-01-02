//! Reading the journal as it was committed: entries and their lines, in the order they were written, filtered and paged without
//! losing or repeating one, with what was covered said beside what was read. Nothing here writes, and nothing here decides whether
//! a caller may read; the caller's scope is taken as given and never widened.

pub mod completeness;
pub mod descriptor;
pub mod filters;
pub mod journal_detail;
pub mod journal_reader;
pub mod journal_reference;
pub mod journal_summary;
pub mod line_reader;
pub mod ordering;
pub mod pagination;
pub mod readers;
pub mod request;
pub mod source_reference;
pub mod streaming;
pub mod verification;

pub use journal_reader::{JournalRecord, LineRecord};
