//! A query that found no rows, and one that was not allowed to look, are told apart.

pub fn says(scanned: bool, rows: usize) -> &'static str {
    match (scanned, rows) {
        (false, _) => "not looked at",
        (true, 0) => "no rows",
        (true, _) => "rows found",
    }
}
