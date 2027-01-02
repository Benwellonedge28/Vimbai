//! Qualitative characteristics: relevance, faithful representation, comparability, verifiability, timeliness and
//! understandability. Each returns flags with the evidence behind them, kept apart from the accounting outcome. A flag
//! never approves or reverses a posting.

pub mod comparability;
pub mod faithful_representation;
pub mod relevance;
pub mod timeliness;
pub mod understandability;
pub mod verifiability;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag {
    pub characteristic: &'static str,
    pub note: String,
    pub evidence: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_carries_its_evidence() {
        let flag = Flag {
            characteristic: "timeliness",
            note: "late".into(),
            evidence: vec!["feed-1".into()],
        };
        assert_eq!(flag.evidence.len(), 1);
    }
}
