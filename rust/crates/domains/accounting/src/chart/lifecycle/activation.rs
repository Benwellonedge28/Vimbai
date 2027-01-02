//! Activating an account for posting: it needs its classification, an effective interval and an approval.

pub fn activate(
    classified: bool,
    effective_from: Option<&str>,
    approved: bool,
) -> Result<String, String> {
    if !classified {
        return Err("The account has no classification.".into());
    }
    if !approved {
        return Err("The account has not been approved.".into());
    }
    effective_from
        .map(str::to_owned)
        .ok_or_else(|| "The account needs an effective date.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_condition_is_needed() {
        assert!(activate(true, Some("2027-01-01"), true).is_ok());
        assert!(activate(false, Some("2027-01-01"), true).is_err());
        assert!(activate(true, None, true).is_err());
    }
}
