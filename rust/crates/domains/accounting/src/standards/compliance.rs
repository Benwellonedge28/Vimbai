//! Compliance assessment: commands to assess and readers of the results, with their provenance. An assessment that ran
//! is not an assessment that passed.

pub mod assessment;
pub mod disclosures;
pub mod evaluator;
pub mod evidence;
pub mod exceptions;
pub mod findings;

#[derive(Debug, PartialEq, Eq)]
pub enum Run {
    Ran { assessment: String },
    Failed(String),
}

#[cfg(test)]
mod tests {
    use super::assessment::Overall;
    use super::*;

    #[test]
    fn running_is_not_passing() {
        let run = Run::Ran {
            assessment: "a-1".into(),
        };
        assert!(matches!(run, Run::Ran { .. }));
        assert_ne!(Overall::Incomplete, Overall::Pass);
    }
}
