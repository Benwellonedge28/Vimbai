//! Policy intervals are inclusive at the start and exclusive at expiry.

pub(in crate::evaluation) fn applies(
    now: i64,
    valid_from: Option<i64>,
    expires_at: Option<i64>,
) -> Option<bool> {
    if valid_from
        .zip(expires_at)
        .is_some_and(|(start, end)| start >= end)
    {
        return None;
    }
    Some(valid_from.is_none_or(|start| now >= start) && expires_at.is_none_or(|end| now < end))
}
