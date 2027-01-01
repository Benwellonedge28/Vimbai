//! Two copies agree at a checkpoint only when it is for the same Book, from the same authority and epoch, at the same place, with the
//! same commitment. Matching totals do not count.

use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointClaim {
    pub book: String,
    pub authority: String,
    pub epoch: u32,
    pub at: u64,
    pub head: Digest,
}

pub fn agree(a: &CheckpointClaim, b: &CheckpointClaim) -> bool {
    a == b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;

    #[test]
    fn the_same_place_under_another_epoch_is_not_agreement() {
        let claim = CheckpointClaim {
            book: "b".into(),
            authority: "server".into(),
            epoch: 1,
            at: 40,
            head: Digest {
                purpose_code: Purpose::Journal.code(),
                bytes: [4; 32],
            },
        };
        assert!(agree(&claim, &claim.clone()));
        assert!(!agree(
            &claim,
            &CheckpointClaim {
                epoch: 2,
                ..claim.clone()
            }
        ));
    }
}
