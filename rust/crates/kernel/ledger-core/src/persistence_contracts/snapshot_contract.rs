//! A read from a store is taken at one cut, held for a lease. A read that runs past its lease may have seen a later cut and is refused,
//! not reported as the earlier one.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadLease {
    pub cut: u64,
    pub until: u64,
}

pub fn finish_read(lease: ReadLease, finished_at: u64) -> Result<u64, LedgerError> {
    if finished_at > lease.until {
        return Err(LedgerError::IncomparableCut);
    }
    Ok(lease.cut)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_past_its_lease_is_refused() {
        let lease = ReadLease {
            cut: 40,
            until: 100,
        };
        assert_eq!(finish_read(lease, 90), Ok(40));
        assert!(finish_read(lease, 101).is_err());
    }
}
