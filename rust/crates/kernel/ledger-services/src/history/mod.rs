//! A Book's history as it was recorded: entries and their corrections, accounts and their earlier settings, documents and their
//! states, each revision kept, in ledger order, read up to a cut and never rewritten by what came later.

pub mod account_history;
pub mod completeness;
pub mod continuity;
pub mod correction_history;
pub mod entry_history;
pub mod historical_metadata;
pub mod history_reference;
pub mod history_segment;
pub mod lifecycle_history;
pub mod ordering;
pub mod pagination;
pub mod reader;
pub mod request;
pub mod sequence;
pub mod source_history;
pub mod streaming;
pub mod transaction_history;
pub mod verification;

pub use history_reference::HistoryRef;
pub use reader::Revision;
