//! A document's state and, apart from it, whether the ledger holds its posting.

pub fn says(state: &str, receipt: Option<&str>) -> String {
    match receipt {
        Some(entry) => format!("{state}, posted as {entry}"),
        None => format!("{state}, with no posting in the ledger"),
    }
}
