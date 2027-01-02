//! How a Book's fields map to an outside format's columns. A field with no column is reported as left out, never
//! silently dropped.

pub fn left_out<'a>(fields: &[&'a str], columns: &[(&str, &str)]) -> Vec<&'a str> {
    fields
        .iter()
        .copied()
        .filter(|field| !columns.iter().any(|(from, _)| from == field))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unmapped_fields_are_named() {
        assert_eq!(
            left_out(
                &["date", "amount", "memo"],
                &[("date", "Date"), ("amount", "Amount")]
            ),
            ["memo"]
        );
    }
}
