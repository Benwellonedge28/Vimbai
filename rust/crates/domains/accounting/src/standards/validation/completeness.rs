//! Completeness of a standards assessment: checked by requirement id and evidence role, never by counting. Each missing
//! part is listed on its own.

use super::Problem;

pub fn check(required: &[(&str, &str)], held: &[(&str, &str)]) -> Result<(), Problem> {
    let missing: Vec<String> = required
        .iter()
        .filter(|pair| !held.contains(pair))
        .map(|(id, role)| format!("{id}/{role}"))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(Problem::Incomplete(missing))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_counts_do_not_make_it_complete() {
        let required = [("r1", "note"), ("r2", "note")];
        let held = [("r1", "note"), ("r1", "review")];
        assert_eq!(
            check(&required, &held),
            Err(Problem::Incomplete(vec!["r2/note".into()]))
        );
    }
}
