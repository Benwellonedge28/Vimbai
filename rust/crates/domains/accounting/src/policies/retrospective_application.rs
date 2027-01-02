//! Applying a policy retrospectively: needs an approved restatement basis. Earlier versions stay, and legal entity
//! boundaries are respected.

pub fn restate(
    approved_basis: Option<&str>,
    entities: &[&str],
    within: &[&str],
) -> Result<String, String> {
    let basis = approved_basis.ok_or("There is no approved basis for restatement.")?;
    if let Some(outside) = entities.iter().find(|entity| !within.contains(entity)) {
        return Err(format!(
            "{outside} is outside the restatement's legal entities."
        ));
    }
    Ok(basis.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restatement_stays_within_its_entities() {
        assert!(restate(None, &["co-a"], &["co-a"]).is_err());
        assert!(restate(Some("IAS 8"), &["co-a", "co-b"], &["co-a"]).is_err());
        assert!(restate(Some("IAS 8"), &["co-a"], &["co-a"]).is_ok());
    }
}
