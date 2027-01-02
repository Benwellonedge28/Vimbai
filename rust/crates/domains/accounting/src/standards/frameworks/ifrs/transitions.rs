//! IFRS transitions: the opening approach, the adoption date and the admitted comparative rules are pinned. Legacy
//! entries stay as they were.

pub struct FirstTimeAdoption {
    pub approach: String,
    pub adoption_date: String,
    pub comparative_rules: Vec<String>,
}

pub fn pin(
    approach: &str,
    adoption_date: &str,
    comparative_rules: &[&str],
) -> Result<FirstTimeAdoption, String> {
    if approach.is_empty() || adoption_date.is_empty() {
        return Err("The approach and adoption date are both pinned.".into());
    }
    Ok(FirstTimeAdoption {
        approach: approach.into(),
        adoption_date: adoption_date.into(),
        comparative_rules: comparative_rules
            .iter()
            .map(|rule| (*rule).to_owned())
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_transition_is_pinned() {
        let pinned = pin("full retrospective", "2027-01-01", &["restate 2026"]).unwrap();
        assert_eq!(pinned.adoption_date, "2027-01-01");
        assert!(pin("", "2027-01-01", &[]).is_err());
    }
}
