//! Drilling down: every row keeps the exact qualified ids beneath it, and what each row may disclose is checked against the
//! reader's current authority.

pub struct Row<'a> {
    pub ids: Vec<&'a str>,
    pub book: &'a str,
}

pub fn visible<'a>(rows: &'a [Row<'a>], allowed_books: &[&str]) -> Vec<&'a Row<'a>> {
    rows.iter()
        .filter(|row| allowed_books.contains(&row.book))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_checked_each_time() {
        let rows = vec![
            Row {
                ids: vec!["je-1/1"],
                book: "b",
            },
            Row {
                ids: vec!["je-9/2"],
                book: "c",
            },
        ];
        let shown = visible(&rows, &["b"]);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].ids, vec!["je-1/1"]);
    }
}
