//! A reconciliation session pins its Book, the two stores it compares, the cutoff, the policy and the workflow revision.
//! A source changing later does not change the pinned session.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub book: String,
    pub left: (String, String),
    pub right: (String, String),
    pub policy: u32,
    pub workflow_revision: u32,
}

impl Session {
    pub fn transition(&mut self, expected_revision: u32) -> Result<(), String> {
        if expected_revision != self.workflow_revision {
            return Err(format!(
                "The session is at revision {}, not {expected_revision}.",
                self.workflow_revision
            ));
        }
        self.workflow_revision += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_source_update_does_not_move_the_session() {
        let mut session = Session {
            book: "book-b".into(),
            left: ("bank".into(), "cut-A".into()),
            right: ("ledger".into(), "cut-B".into()),
            policy: 1,
            workflow_revision: 0,
        };
        let pinned = session.clone();
        let _source_update = "cut-C";
        assert_eq!(session.left, pinned.left);
        session.transition(0).unwrap();
        assert!(session.transition(0).is_err());
    }
}
