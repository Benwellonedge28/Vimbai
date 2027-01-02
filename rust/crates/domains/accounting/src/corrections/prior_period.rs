//! Correcting a prior period: under the approved policy, with the result as known at the time kept.

pub fn correct(policy_allows: bool, material: bool) -> Result<&'static str, String> {
    match (policy_allows, material) {
        (true, true) => Ok("restate the prior period"),
        (true, false) => Ok("correct in the current period"),
        (false, _) => Err("The policy does not allow a prior-period correction.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_errors_are_restated() {
        assert_eq!(correct(true, true).unwrap(), "restate the prior period");
        assert!(correct(false, true).is_err());
    }
}
