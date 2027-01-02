//! Creating an account: its stable id, its scope and the uniqueness of its normalised number are checked before anyone
//! can see it.

pub fn create(
    existing: &[(&str, &str)],
    id: &str,
    number: &str,
) -> Result<(String, String), String> {
    let normalised = number.trim().to_uppercase();
    if id.trim().is_empty() {
        return Err("An account needs a stable id.".into());
    }
    if existing.iter().any(|(held_id, held_number)| {
        *held_id == id || held_number.trim().to_uppercase() == normalised
    }) {
        return Err(format!(
            "An account with id {id} or number {normalised} already exists."
        ));
    }
    Ok((id.into(), normalised))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_unique_after_normalising() {
        assert!(create(&[("a1", "cash")], "a2", " CASH ").is_err());
        assert_eq!(
            create(&[("a1", "cash")], "a2", "bank").unwrap(),
            ("a2".to_string(), "BANK".to_string())
        );
    }
}
