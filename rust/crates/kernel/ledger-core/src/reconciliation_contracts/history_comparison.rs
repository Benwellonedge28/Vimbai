//! Comparing a Book's effects at two points is only meaningful when the later history grows from the earlier one. Two histories that
//! parted before the earlier point are not compared; the place they parted is reported.

use crate::integrity::hash_chains::Committed;
use crate::integrity::history::fork_detection::{find_fork, Fork};

pub fn comparable(earlier: &[Committed], later: &[Committed]) -> Result<(), u64> {
    match find_fork(earlier, later) {
        Fork::None if later.len() >= earlier.len() => Ok(()),
        Fork::None => Err(later.len() as u64 + 1),
        Fork::At(at) => Err(at),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;
    use crate::integrity::digest::Digest;

    #[test]
    fn histories_that_parted_are_not_compared() {
        let digest = |byte| Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [byte; 32],
        };
        let at = |seq, byte| Committed {
            sequence: seq,
            predecessor: digest(0),
            digest: digest(byte),
        };
        assert!(comparable(&[at(1, 1)], &[at(1, 1), at(2, 2)]).is_ok());
        assert_eq!(
            comparable(&[at(1, 1), at(2, 2)], &[at(1, 1), at(2, 3)]),
            Err(2)
        );
    }
}
