//! Versioned signature formats supported by the security document provider.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SignatureAlgorithm {
    Es256V1,
}

impl SignatureAlgorithm {
    pub const fn wire_name(self) -> &'static str {
        match self {
            Self::Es256V1 => "ES256",
        }
    }
}
