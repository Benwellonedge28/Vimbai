//! A query's filters narrowed to the caller's accounts before any row is read; a later page does not get back what was taken away.

pub fn narrowed(asked: &[String], allowed: &[String]) -> Vec<String> {
    asked
        .iter()
        .filter(|account| allowed.contains(account))
        .cloned()
        .collect()
}
