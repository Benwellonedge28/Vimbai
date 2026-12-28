//! A digest of something too large to hold at once.

use std::io::{ErrorKind, Read};

use sha2::Digest as _;

use crate::cryptography::digest::Digest;
use crate::errors::{CommonError, ResourceError, ValidationError};
use crate::validation::{WorkBudget, WorkCost};

/// Takes bytes piece by piece. How long the whole is has to be known beforehand, so that a piece missing at the end is noticed.
#[derive(Clone, Debug)]
pub struct StreamDigest {
    hasher: sha2::Sha256,
    missing: u64,
}

impl StreamDigest {
    pub fn expecting(length: u64) -> Self {
        StreamDigest {
            hasher: sha2::Sha256::new(),
            missing: length,
        }
    }

    /// The next piece, in order. More than was announced is an error.
    pub fn update(&mut self, piece: &[u8]) -> Result<(), ValidationError> {
        let missing = self.missing.checked_sub(piece.len() as u64);
        self.missing = missing.ok_or(ValidationError::Conflict)?;
        self.hasher.update(piece);
        Ok(())
    }

    /// The digest of the whole. If some of it never came there is none.
    pub fn finish(self) -> Result<Digest, CommonError> {
        if self.missing != 0 {
            return Err(ValidationError::Unverified.into());
        }
        Ok(Digest::of_sha256(self.hasher.finalize().into()))
    }
}

/// Read all of a file or connection of a known length. If reading fails, stops early or goes on too long there is no digest.
pub fn digest_reader(
    mut source: impl Read,
    length: u64,
    budget: &mut WorkBudget,
) -> Result<Digest, CommonError> {
    let mut digest = StreamDigest::expecting(length);
    let mut piece = [0; 8192];
    loop {
        match source.read(&mut piece) {
            Ok(0) => return digest.finish(),
            Ok(read) => {
                budget.charge(WorkCost::work(read as u64))?;
                digest.update(&piece[..read])?;
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {
                budget.charge(WorkCost::work(1))?;
            }
            Err(error) if error.kind() == ErrorKind::OutOfMemory => {
                return Err(ResourceError::AllocationFailed.into());
            }
            Err(_) => return Err(ValidationError::Unverified.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptography::hashing::sha256;

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost::work(100_000))
    }

    #[test]
    fn however_it_is_cut_the_whole_has_one_digest() {
        let whole: Vec<u8> = (0..20_000_u32).map(|n| (n % 251) as u8).collect();
        let expected = Ok(sha256(&whole));
        for size in [1, 63, 64, 65, 8192, 20_000] {
            let mut digest = StreamDigest::expecting(whole.len() as u64);
            for piece in whole.chunks(size) {
                digest.update(piece).expect("in range");
            }
            assert_eq!(digest.finish(), expected);
        }
        assert_eq!(digest_reader(&whole[..], 20_000, &mut budget()), expected);
    }

    #[test]
    fn a_stream_that_stops_early_or_runs_over_has_no_digest() {
        let mut two_of_three = StreamDigest::expecting(3);
        two_of_three.update(b"ab").expect("in range");
        assert_eq!(
            two_of_three.finish(),
            Err(ValidationError::Unverified.into())
        );
        let read = |length| digest_reader(&b"abc"[..], length, &mut budget());
        assert!(read(3).is_ok());
        assert_eq!(read(4), Err(ValidationError::Unverified.into()));
        assert_eq!(read(2), Err(ValidationError::Conflict.into()));
    }

    #[test]
    fn a_failing_disk_and_a_spent_budget_give_no_digest() {
        struct Failing;
        impl Read for Failing {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("disk"))
            }
        }
        assert_eq!(
            digest_reader(Failing, 0, &mut budget()),
            Err(ValidationError::Unverified.into())
        );
        let mut little = WorkBudget::new(WorkCost::work(2));
        assert_eq!(
            digest_reader(&b"abc"[..], 3, &mut little),
            Err(ResourceError::WorkExceeded.into())
        );
    }
}
