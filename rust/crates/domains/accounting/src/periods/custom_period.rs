//! Custom periods: checked to overlap nothing and to have an explicit scope before approval. An issued report is never
//! reinterpreted because of a new period.

pub fn validate(
    existing: &[(&str, &str)],
    from: &str,
    until: &str,
    scope: Option<&str>,
) -> Result<(), String> {
    scope.ok_or("A custom period needs an explicit scope.")?;
    if from >= until {
        return Err("A period ends after it starts.".into());
    }
    if existing
        .iter()
        .any(|(held_from, held_until)| from < *held_until && *held_from < until)
    {
        return Err("The period overlaps an existing one.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlaps_are_refused() {
        let existing = [("2027-01-01", "2027-02-01")];
        assert!(validate(&existing, "2027-02-01", "2027-03-01", Some("book-b")).is_ok());
        assert!(validate(&existing, "2027-01-15", "2027-02-15", Some("book-b")).is_err());
        assert!(validate(&existing, "2027-02-01", "2027-03-01", None).is_err());
    }
}
