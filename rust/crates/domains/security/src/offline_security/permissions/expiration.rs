//! Apply a bounded validity interval conservatively.

use vimbai_store::{read::refused, StoreError};

use crate::{
    delegation::expiration::DelegationWindow,
    offline_security::time::trusted_time_contract::TrustedTimeWindow,
};

pub(crate) fn require_active(
    starts_at: u64,
    expires_at: u64,
    limit: u64,
    time: TrustedTimeWindow,
) -> Result<DelegationWindow, StoreError> {
    let invalid = || refused("offline lease is outside its permitted validity window");
    let window = DelegationWindow::new(starts_at, expires_at).map_err(|_| invalid())?;
    if window.duration() > limit {
        return Err(invalid());
    }
    window.require_current(time).map_err(|_| invalid())?;
    Ok(window)
}
