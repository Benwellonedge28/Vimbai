#![forbid(unsafe_code)]
//! Security acceptance: tampering, downgrades, hostile containers, leaks, tenant isolation, truncation and exports
//! nobody allowed.

#[path = "../support/mod.rs"]
mod support;

mod ciphertext_tampering;
mod downgrade;
mod malicious_container;
mod metadata_leakage;
mod tenant_isolation;
mod truncation;
mod unauthorized_export;
