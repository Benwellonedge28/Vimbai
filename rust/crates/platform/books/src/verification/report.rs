//! The verification report: each check with its result and detail, the overall trust, and the container it was run on.

use serde_json::{json, Value};

use super::trust_status::{trust, Trust};
use super::{content_verification, format_verification, manifest_verification, Check};

pub fn verify(container: &[u8]) -> Value {
    let checks = vec![
        format_verification::check(container),
        manifest_verification::check(container),
        content_verification::check(container),
    ];
    render(&vimbai_common::hash::sha256_hex(container), &checks)
}

pub fn render(container_sha256: &str, checks: &[Check]) -> Value {
    json!({
        "container_sha256": container_sha256,
        "checks": checks.iter().map(|check| json!({"name": check.name, "passed": check.passed, "detail": check.detail})).collect::<Vec<_>>(),
        "trust": match trust(checks) {
            Trust::Verified => json!("verified"),
            Trust::NotVerified { failed } => json!({"not_verified": failed}),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn a_sound_container_verifies_and_a_truncated_one_does_not() {
        let (_, bytes) = sample_container();
        assert_eq!(verify(&bytes)["trust"], json!("verified"));
        assert_ne!(
            verify(&bytes[..bytes.len() - 3])["trust"],
            json!("verified")
        );
    }
}
