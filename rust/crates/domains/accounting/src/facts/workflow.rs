//! The workflow: each stage moves on only from its own evidence, retries of a stage change nothing, and no stage knows
//! or cares who asked.

use std::collections::BTreeMap;

#[derive(Default)]
pub struct Workflow {
    done: BTreeMap<String, String>,
}

impl Workflow {
    /// Complete a stage once; the same evidence again is a retry, different evidence is refused.
    pub fn complete(&mut self, stage: &str, evidence: &str) -> Result<bool, String> {
        match self.done.get(stage) {
            Some(held) if held == evidence => Ok(false),
            Some(_) => Err(format!("{stage} is already complete on other evidence.")),
            None if evidence.is_empty() => Err(format!("{stage} needs its own evidence.")),
            None => {
                self.done.insert(stage.to_owned(), evidence.to_owned());
                Ok(true)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_retry_changes_nothing() {
        let mut workflow = Workflow::default();
        assert!(workflow.complete("review", "rev-1").unwrap());
        assert!(!workflow.complete("review", "rev-1").unwrap());
        assert!(workflow.complete("review", "rev-2").is_err());
        assert!(workflow.complete("post", "").is_err());
    }
}
