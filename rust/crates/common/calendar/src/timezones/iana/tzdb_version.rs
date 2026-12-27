//! Which edition of the database this is.

use super::TZDB;

/// Such as `2026f`.
pub fn version() -> &'static str {
    TZDB.lines()
        .next()
        .and_then(|line| line.strip_prefix("# version "))
        .unwrap_or("unknown")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_edition_is_known() {
        let version = super::version();
        assert_eq!(version.len(), 5, "{version}");
        assert!(version.starts_with("20"), "{version}");
    }
}
