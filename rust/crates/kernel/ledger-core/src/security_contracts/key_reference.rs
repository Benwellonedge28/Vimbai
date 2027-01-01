//! A key named by Security: its id, what it is for and its state. The kernel holds no key material; a key meant for one purpose is not
//! accepted for another.

use crate::integrity::checkpoints::KeyStatus;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyRef {
    pub key: String,
    pub purpose: String,
    pub status: KeyStatus,
}

impl KeyRef {
    pub fn usable_for(&self, purpose: &str) -> bool {
        self.purpose == purpose && self.status == KeyStatus::Valid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checkpoint_key_does_not_sign_anything_else_and_a_revoked_key_signs_nothing() {
        let key = KeyRef {
            key: "k-1".into(),
            purpose: "checkpoint".into(),
            status: KeyStatus::Valid,
        };
        assert!(key.usable_for("checkpoint"));
        assert!(!key.usable_for("receipt"));
        assert!(!KeyRef {
            status: KeyStatus::Revoked,
            ..key
        }
        .usable_for("checkpoint"));
    }
}
