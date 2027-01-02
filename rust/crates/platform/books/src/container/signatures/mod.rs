//! Signatures over a container: what was asked to be signed, the signing owner's result, and a later verification, each
//! kept apart. Books does not sign, and a signature decides nothing about access.

pub mod signature_manifest;
pub mod signer_reference;
pub mod signing_request;
pub mod verification_evidence;
