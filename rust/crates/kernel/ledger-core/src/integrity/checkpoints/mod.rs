//! Trusted markers of a history: "this Book's history reached this commitment at this position", kept where the ledger's own
//! administrator cannot rewrite it. A hash chain alone cannot show its last entries were removed or that it was rebuilt; a checkpoint
//! from an independent source can. This module holds no key and checks no signature: a signature is checked elsewhere and its result
//! is bound here to the exact checkpoint bytes.

pub mod history_binding;
pub mod model;
pub mod sequence_binding;
pub mod signed_evidence;
pub mod trusted_reference;
pub mod verification;

pub use model::Checkpoint;
pub use signed_evidence::SignatureEvidence;
pub use trusted_reference::{KeyStatus, TrustReference};
pub use verification::{verify_checkpoint, CheckpointResult};

#[cfg(test)]
mod tests;
