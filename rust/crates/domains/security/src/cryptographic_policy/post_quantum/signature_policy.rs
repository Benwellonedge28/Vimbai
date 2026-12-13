//! Declare the exact signature checks required for one payload.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostQuantumSignature {
    MlDsa44,
    MlDsa65,
    MlDsa87,
    SlhDsaSha2_128s,
    #[serde(rename = "slh_dsa_shake_128s")]
    SlhDsaShake128s,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum SignatureSuite {
    Es256,
    PostQuantum { algorithm: PostQuantumSignature },
    HybridEs256 { algorithm: PostQuantumSignature },
}

impl SignatureSuite {
    pub(crate) fn includes_post_quantum(self) -> bool {
        !matches!(self, Self::Es256)
    }
}
