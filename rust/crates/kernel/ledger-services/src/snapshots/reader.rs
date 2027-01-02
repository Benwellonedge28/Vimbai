//! Every read in a snapshot uses its lease. When the lease runs out the reads stop as stale; they do not carry on at another cut.

use crate::foundation::ServiceError;

pub struct Lease {
    pub snapshot: String,
    pub until: u64,
}

pub fn read<T>(lease: &Lease, now: u64, read: impl FnOnce() -> T) -> Result<T, ServiceError> {
    if now > lease.until {
        return Err(ServiceError::Unavailable {
            source: format!("snapshot {}", lease.snapshot),
            retry: true,
        });
    }
    Ok(read())
}
