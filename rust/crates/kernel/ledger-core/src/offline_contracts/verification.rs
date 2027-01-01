//! Before offline work is shown as part of the books, four things are checked apart: the device was allowed, the work is the same work,
//! its history joins the server's, and the server committed it. The answer lists which failed.

pub fn failed_checks(
    authority: bool,
    identity: bool,
    history: bool,
    committed: bool,
) -> Vec<&'static str> {
    [
        ("authority", authority),
        ("identity", identity),
        ("history", history),
        ("committed", committed),
    ]
    .into_iter()
    .filter(|(_, ok)| !ok)
    .map(|(name, _)| name)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_failed_check_is_named() {
        assert!(failed_checks(true, true, true, true).is_empty());
        assert_eq!(
            failed_checks(true, false, true, false),
            vec!["identity", "committed"]
        );
    }
}
