//! Combining contracts: only under the approved policy, when their rights and obligations belong together, and with each
//! original contract still traceable.

pub fn combine(
    contracts: &[&str],
    policy_allows: bool,
    interdependent: bool,
) -> Result<String, String> {
    if !policy_allows || !interdependent {
        return Err("These contracts may not be combined.".into());
    }
    Ok(format!("combined({})", contracts.join("+")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_combination_keeps_its_originals() {
        assert_eq!(
            combine(&["c1", "c2"], true, true).unwrap(),
            "combined(c1+c2)"
        );
        assert!(combine(&["c1", "c2"], true, false).is_err());
    }
}
