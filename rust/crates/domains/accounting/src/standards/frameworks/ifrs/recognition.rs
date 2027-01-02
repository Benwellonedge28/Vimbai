//! IFRS recognition: the approved recognition rule and its required input roles for the declared scope and date. If the
//! mapping is incomplete, it declines.

pub struct RecognitionRule {
    pub id: String,
    pub scope: String,
    pub from: String,
    pub input_roles: Vec<String>,
}

pub fn select<'a>(
    rules: &'a [RecognitionRule],
    scope: &str,
    on: &str,
) -> Result<&'a RecognitionRule, String> {
    let found = rules
        .iter()
        .filter(|rule| rule.scope == scope && rule.from.as_str() <= on)
        .max_by(|a, b| a.from.cmp(&b.from))
        .ok_or_else(|| format!("No recognition rule is mapped for {scope}."))?;
    if found.input_roles.is_empty() {
        return Err(format!(
            "{} names no input roles, so the mapping is incomplete.",
            found.id
        ));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_incomplete_mapping_declines() {
        let rules = vec![
            RecognitionRule {
                id: "rev".into(),
                scope: "revenue".into(),
                from: "2026-01-01".into(),
                input_roles: vec!["contract".into()],
            },
            RecognitionRule {
                id: "lease".into(),
                scope: "lease".into(),
                from: "2026-01-01".into(),
                input_roles: vec![],
            },
        ];
        assert_eq!(select(&rules, "revenue", "2027-01-31").unwrap().id, "rev");
        assert!(select(&rules, "lease", "2027-01-31").is_err());
        assert!(select(&rules, "tax", "2027-01-31").is_err());
    }
}
