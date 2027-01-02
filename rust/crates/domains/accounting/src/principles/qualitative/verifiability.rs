//! Verifiability: someone else can re-run the evaluation from the same authorised source and policy and get the same
//! answer. A matching checksum proves the bytes are the same, not that the business record is complete.

pub fn verify<F: Fn(&str, &str) -> String>(
    evaluate: F,
    source: &str,
    policy: &str,
    issued: &str,
) -> bool {
    evaluate(source, policy) == issued
}

pub fn checksum_proves_completeness() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn re_evaluation_gives_the_same_answer() {
        let evaluate = |source: &str, policy: &str| format!("{source}@{policy}");
        assert!(verify(evaluate, "facts-1", "p1", "facts-1@p1"));
        assert!(!verify(evaluate, "facts-1", "p2", "facts-1@p1"));
        assert!(!checksum_proves_completeness());
    }
}
