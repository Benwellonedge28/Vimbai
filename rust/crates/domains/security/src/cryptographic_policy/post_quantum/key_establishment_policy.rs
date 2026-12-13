//! Require an exact combination from an authenticated channel provider.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MlKem {
    MlKem512,
    MlKem768,
    MlKem1024,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassicalGroup {
    P256,
    X25519,
}

/// Algorithm requirements, without assigning a protocol code point or a combiner.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum KeyEstablishment {
    Classical { group: ClassicalGroup },
    PostQuantum { kem: MlKem },
    Hybrid { group: ClassicalGroup, kem: MlKem },
}

impl KeyEstablishment {
    pub(crate) fn includes_post_quantum(self) -> bool {
        matches!(self, Self::PostQuantum { .. } | Self::Hybrid { .. })
    }
}
