//! Account code uniqueness within a chart namespace, checked at commit. How codes are case-normalised is itself versioned
//! policy.

pub fn unique(existing: &[&str], candidate: &str, case_insensitive: bool) -> bool {
    let normalise = |code: &str| {
        if case_insensitive {
            code.trim().to_lowercase()
        } else {
            code.trim().to_owned()
        }
    };
    !existing
        .iter()
        .any(|held| normalise(held) == normalise(candidate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_rules_are_policy() {
        assert!(!unique(&["CASH"], "cash", true));
        assert!(unique(&["CASH"], "cash", false));
    }
}
