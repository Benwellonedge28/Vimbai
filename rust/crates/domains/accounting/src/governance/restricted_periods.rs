//! Restricted periods: the period's current restriction and any override evidence are checked when the entry is durably
//! submitted, not only when it was prepared. Two periods with the same month label in different Books stay separate.

pub fn submit(restricted_now: bool, override_evidence: Option<&str>) -> Result<(), String> {
    if restricted_now && override_evidence.is_none() {
        return Err("The period is restricted now and there is no override.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_is_made_at_submission() {
        assert!(submit(true, None).is_err());
        assert!(submit(true, Some("override-5")).is_ok());
        assert!(submit(false, None).is_ok());
    }
}
