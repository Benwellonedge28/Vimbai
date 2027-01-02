//! Following a transaction through the Book: from a document or an entry to the entries it posted, their corrections, the payments
//! that settled them and the approvals behind them. Each link carries why it is a link; a shared date or amount is never one. This
//! only reads.

pub mod approval_references;
pub mod completeness;
pub mod correction_links;
pub mod cross_book_references;
pub mod financial_effects;
pub mod integrity_links;
pub mod journal_reference;
pub mod lifecycle_links;
pub mod related_transactions;
pub mod request;
pub mod settlement_links;
pub mod source_documents;
pub mod source_reference;
pub mod trace_graph;
pub mod trace_reader;
pub mod transaction_reference;
pub mod verification;

pub use trace_graph::{Edge, EdgeKind, TraceGraph};
