//! Validating a policy's application: every effective input is present and the action is authorised. A required treatment
//! that has no supporting evidence is refused.

pub fn validate(
    inputs: &[(&str, bool)],
    authorised: bool,
    evidence_for_treatment: bool,
) -> Result<(), Vec<String>> {
    let mut problems: Vec<String> = inputs
        .iter()
        .filter(|(_, present)| !present)
        .map(|(name, _)| format!("{name} is missing"))
        .collect();
    if !authorised {
        problems.push("not authorised".into());
    }
    if !evidence_for_treatment {
        problems.push("the required treatment has no evidence".into());
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_problem_is_named() {
        assert!(validate(&[("rate", true)], true, true).is_ok());
        assert_eq!(
            validate(&[("rate", false)], false, true).unwrap_err().len(),
            2
        );
    }
}
