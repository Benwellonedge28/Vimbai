//! Interpret the signed approval's lifetime on the server clock.

use std::num::NonZeroU64;

use vimbai_store::StoreError;

pub(crate) fn checked_window(
    approved_at: u64,
    expires_at: u64,
    now_micros: i64,
    max_validity: NonZeroU64,
) -> Result<(i64, i64), StoreError> {
    let invalid =
        || StoreError::Forbidden("journal approval is outside its validity window".into());
    let now = u64::try_from(now_micros.div_euclid(1_000_000)).map_err(|_| invalid())?;
    if approved_at > now
        || expires_at <= now
        || expires_at
            .checked_sub(approved_at)
            .is_none_or(|duration| duration > max_validity.get())
    {
        return Err(invalid());
    }
    let to_micros = |time| {
        i64::try_from(time)
            .ok()
            .and_then(|value| value.checked_mul(1_000_000))
            .ok_or_else(invalid)
    };
    Ok((to_micros(approved_at)?, to_micros(expires_at)?))
}
