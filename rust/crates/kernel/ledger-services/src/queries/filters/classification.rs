//! A classification filter matches a code in one scheme edition. An old free-text label is not a code.

pub fn keeps(code: &str, edition: u64, row_code: Option<(&str, u64)>) -> bool {
    row_code == Some((code, edition))
}
