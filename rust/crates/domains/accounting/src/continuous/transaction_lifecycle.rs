//! The transaction lifecycle: one state change per revision, each with the evidence it was made on and the effect's
//! identity, so a retry can never split an operation in two.

use std::collections::BTreeMap;

#[derive(Default)]
pub struct Lifecycle {
    transitions: BTreeMap<u64, (String, String)>,
}

impl Lifecycle {
    pub fn transition(&mut self, revision: u64, state: &str, evidence: &str) -> Result<(), String> {
        match self.transitions.get(&revision) {
            Some((held_state, held_evidence))
                if held_state == state && held_evidence == evidence =>
            {
                Ok(())
            }
            Some(_) => Err(format!(
                "Revision {revision} already moved to another state."
            )),
            None => {
                self.transitions
                    .insert(revision, (state.to_owned(), evidence.to_owned()));
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_retry_cannot_fork_the_operation() {
        let mut lifecycle = Lifecycle::default();
        lifecycle.transition(1, "submitted", "ev-1").unwrap();
        lifecycle.transition(1, "submitted", "ev-1").unwrap();
        assert!(lifecycle.transition(1, "committed", "ev-2").is_err());
    }
}
