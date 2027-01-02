//! Consistency across assessment records: the scope, the rule edition and the evidence cut must agree. Newer evidence
//! means the result has to be evaluated again.

use super::Problem;

pub struct Record {
    pub scope: String,
    pub edition: String,
    pub evidence_revision: u32,
}

pub fn check(records: &[Record], latest_evidence_revision: u32) -> Result<(), Problem> {
    let Some(first) = records.first() else {
        return Ok(());
    };
    if records
        .iter()
        .any(|record| record.scope != first.scope || record.edition != first.edition)
    {
        return Err(Problem::Contradictory(vec!["scope or edition".into()]));
    }
    if records
        .iter()
        .any(|record| record.evidence_revision < latest_evidence_revision)
    {
        return Err(Problem::Unqualified(
            "Newer evidence has arrived; evaluate again.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_evidence_needs_a_new_evaluation() {
        let records = [Record {
            scope: "book-b".into(),
            edition: "2026".into(),
            evidence_revision: 3,
        }];
        assert!(check(&records, 3).is_ok());
        assert!(matches!(check(&records, 4), Err(Problem::Unqualified(_))));
    }
}
