//! Checks in order with what each needs. A check whose prerequisite did not pass is not run, and does not count as run.

use std::collections::BTreeMap;

use crate::verification::result::Outcome;

pub fn run(
    order: &[(&str, &[&str])],
    mut check: impl FnMut(&str) -> Outcome,
) -> BTreeMap<String, Outcome> {
    let mut outcomes: BTreeMap<String, Outcome> = BTreeMap::new();
    for (name, needs) in order {
        let unmet: Vec<&&str> = needs
            .iter()
            .filter(|need| outcomes.get(**need) != Some(&Outcome::Pass))
            .collect();
        let outcome = if unmet.is_empty() {
            check(name)
        } else {
            Outcome::NotRun(format!("it needs {unmet:?} first"))
        };
        outcomes.insert((*name).to_owned(), outcome);
    }
    outcomes
}
