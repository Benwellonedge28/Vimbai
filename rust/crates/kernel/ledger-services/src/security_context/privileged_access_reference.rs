//! A privileged permission for one operation, used for that operation only.

pub fn applies(granted_for: &str, operation: &str) -> bool {
    granted_for == operation
}
