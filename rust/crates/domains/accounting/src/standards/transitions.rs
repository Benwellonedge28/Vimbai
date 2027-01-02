//! Transitions between editions: the successor is staged, evaluated alongside the old one, reconciled and then activated
//! in one step against the expected revision. Published output is never rewritten in place.

#[derive(Debug, Default)]
pub struct Transition {
    pub active: String,
    pub staged: Option<String>,
    pub revision: u32,
    pub history: Vec<String>,
}

impl Transition {
    pub fn stage(&mut self, successor: &str) {
        self.staged = Some(successor.to_owned());
    }

    /// Activate the staged edition if the caller saw the current revision and a reconciliation links old to new.
    pub fn activate(
        &mut self,
        expected_revision: u32,
        reconciliation: Option<&str>,
    ) -> Result<(), String> {
        if expected_revision != self.revision {
            return Err(format!(
                "The configuration is at revision {}, not {expected_revision}.",
                self.revision
            ));
        }
        let Some(successor) = self.staged.take() else {
            return Err("Nothing is staged.".into());
        };
        if reconciliation.is_none() {
            self.staged = Some(successor);
            return Err("A reconciliation from the old edition to the new one is needed.".into());
        }
        self.history
            .push(std::mem::replace(&mut self.active, successor));
        self.revision += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interrupted_replacement_keeps_the_old_edition() {
        let mut transition = Transition {
            active: "2026".into(),
            ..Transition::default()
        };
        transition.stage("2027");
        assert_eq!(transition.active, "2026");
        assert!(transition.activate(0, None).is_err());
        transition.activate(0, Some("recon-1")).unwrap();
        assert_eq!(transition.active, "2027");
        assert!(transition.activate(0, Some("recon-2")).is_err());
        assert_eq!(transition.history, vec!["2026".to_string()]);
    }
}
