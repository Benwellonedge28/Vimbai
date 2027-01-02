//! Findings keep stable ids and a remediation state with reasons that reveal nothing sensitive. A later review changes a
//! finding's disposition by adding a revision, never by overwriting.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision {
    pub disposition: String,
    pub reason: String,
    pub reviewer: String,
}

#[derive(Debug)]
pub struct Finding {
    pub id: String,
    pub revisions: Vec<Revision>,
}

impl Finding {
    pub fn review(&mut self, revision: Revision) {
        self.revisions.push(revision);
    }

    pub fn current(&self) -> Option<&Revision> {
        self.revisions.last()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_review_adds_a_revision() {
        let mut finding = Finding {
            id: "f-1".into(),
            revisions: vec![Revision {
                disposition: "open".into(),
                reason: "note missing".into(),
                reviewer: "a".into(),
            }],
        };
        finding.review(Revision {
            disposition: "remediated".into(),
            reason: "note added".into(),
            reviewer: "b".into(),
        });
        assert_eq!(finding.current().unwrap().disposition, "remediated");
        assert_eq!(finding.revisions.len(), 2);
    }
}
