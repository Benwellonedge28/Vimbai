//! The one door to posting: every rule, in a fixed order, before anything is written. What comes out is a validated intent, not a
//! receipt: only a saved entry gets a receipt, and the store gives it.

pub mod batch;
pub mod commitment_plan;
pub mod constraints;
pub mod effect;
pub mod effect_set;
pub mod intent;
pub mod postconditions;
pub mod preconditions;
pub mod provenance;
pub mod rejection;
pub mod request;
pub mod validated_intent;
pub mod verification;

pub use validated_intent::{validate_posting, PostingOutcome, ValidatedIntent};
