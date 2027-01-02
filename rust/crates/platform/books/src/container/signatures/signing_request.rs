//! A request to sign a container: the exact package and edition. Asking is not signing.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigningRequest {
    pub package: String,
    pub edition: u32,
    pub manifest_sha256: String,
}

pub fn is_signed(_request: &SigningRequest) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_not_a_signature() {
        assert!(!is_signed(&SigningRequest {
            package: "p".into(),
            edition: 1,
            manifest_sha256: "0".repeat(64)
        }));
    }
}
