//! Privacy-preserving proofs. Only the statement of a claim is built; proving needs an approved provider, which there is not.

pub mod commitment_binding;
pub mod provider_contract;
pub mod public_inputs;
pub mod statement;
pub mod verification;
