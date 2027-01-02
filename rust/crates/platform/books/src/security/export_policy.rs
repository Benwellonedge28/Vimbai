//! What may leave in an export: the categories asked for are recorded apart from those the owner approved, and only the
//! approved ones go.

pub fn exportable<'a>(requested: &[&'a str], approved: &[&str]) -> Vec<&'a str> {
    requested
        .iter()
        .copied()
        .filter(|category| approved.contains(category))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_approved_categories_leave() {
        assert_eq!(exportable(&["ledger", "payroll"], &["ledger"]), ["ledger"]);
    }
}
