//! The life of a financial document: drafted, submitted, approved, posted, returned, cancelled, archived. A move is checked against
//! the state map, the revision the caller saw and the evidence it needs, then recorded once. A document's state is never proof of a
//! posting; only the ledger's receipt is.

pub mod actor_evidence;
pub mod concurrency;
pub mod document_reference;
pub mod document_revision;
pub mod history;
pub mod idempotency;
pub mod lifecycle_policy;
pub mod lifecycle_version;
pub mod postconditions;
pub mod posting_receipt;
pub mod preconditions;
pub mod revision_binding;
pub mod state;
pub mod state_catalogue;
pub mod state_reference;
pub mod transition;
pub mod transition_context;
pub mod transition_request;
pub mod transition_result;
pub mod transitions;
pub mod verification;

pub use state::State;
pub use transition::apply;
pub use transition_result::Outcome;
