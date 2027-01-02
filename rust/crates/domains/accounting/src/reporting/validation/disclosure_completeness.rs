//! Disclosure completeness: every field the policy requires is checked, along with the grade of its evidence. A missing
//! input is reported, never quietly dropped.

pub fn missing<'a>(
    required: &[&'a str],
    provided: &[(&str, &str)],
    minimum_grade: &str,
) -> Vec<&'a str> {
    required
        .iter()
        .filter(|field| {
            !provided
                .iter()
                .any(|(name, grade)| name == *field && *grade >= minimum_grade)
        })
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weakly_evidenced_field_counts_as_missing() {
        let provided = [
            ("lease_terms", "b-reviewed"),
            ("related_parties", "a-draft"),
        ];
        assert_eq!(
            missing(
                &["lease_terms", "related_parties", "tax"],
                &provided,
                "b-reviewed"
            ),
            vec!["related_parties", "tax"]
        );
    }
}
