//! Standards validation: typed checks that report malformed, incomplete, contradictory or unqualified states. They
//! report; they adopt no policy.

pub mod completeness;
pub mod consistency;
pub mod rule_conflicts;

#[derive(Debug, PartialEq, Eq)]
pub enum Problem {
    Malformed(String),
    Incomplete(Vec<String>),
    Contradictory(Vec<String>),
    Unqualified(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problems_are_typed() {
        assert_ne!(Problem::Incomplete(vec![]), Problem::Contradictory(vec![]));
    }
}
