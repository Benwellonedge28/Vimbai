//! Exporting needs its own permission; reading on screen is not enough.

pub fn may_export(actions: &[&str]) -> bool {
    actions.contains(&"export")
}
