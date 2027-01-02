//! A payroll fact: the approved pay run's identity, the entity, the period, the approved revisions and the movements it
//! produced.

#[derive(Debug, PartialEq, Eq)]
pub struct PayrollFact {
    pub run: String,
    pub entity: String,
    pub period: String,
    pub revision: u32,
    pub movements: Vec<String>,
}

pub fn accept(
    run: &str,
    entity: &str,
    period: &str,
    approved_revision: Option<u32>,
    movements: &[&str],
) -> Result<PayrollFact, String> {
    Ok(PayrollFact {
        run: run.into(),
        entity: entity.into(),
        period: period.into(),
        revision: approved_revision.ok_or("The pay run has no approved revision.")?,
        movements: movements.iter().map(|item| (*item).to_owned()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_approved_runs_are_facts() {
        assert!(accept("run-1", "co-a", "2027-01", None, &[]).is_err());
        assert_eq!(
            accept("run-1", "co-a", "2027-01", Some(2), &["mv-1"])
                .unwrap()
                .revision,
            2
        );
    }
}
