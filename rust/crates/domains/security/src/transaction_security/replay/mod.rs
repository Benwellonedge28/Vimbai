//! Stable operation identity and exact request binding.

pub mod idempotency_contract;
pub(crate) mod request_binding;
pub mod nonce_policy;
pub(crate) mod duplicate_detection;
pub(crate) mod sequence_policy;
