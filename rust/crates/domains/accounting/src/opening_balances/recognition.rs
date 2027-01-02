//! Recognising opening balances: the recognition criteria are applied, and any adjustment or exclusion the policy allows is
//! written down.

pub fn recognise(meets_criteria: bool, exclusion_reason: Option<&str>) -> Result<bool, String> {
    match (meets_criteria, exclusion_reason) {
        (true, _) => Ok(true),
        (false, Some(_)) => Ok(false),
        (false, None) => Err("An excluded balance needs its reason recorded.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_exclusion_is_documented() {
        assert!(recognise(false, None).is_err());
        assert!(!recognise(false, Some("not an asset under the policy")).unwrap());
    }
}
