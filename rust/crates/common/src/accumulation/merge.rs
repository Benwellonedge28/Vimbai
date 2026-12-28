//! Putting two totals together.

use super::incremental::Run;
use super::RunningTotal;
use crate::errors::{CommonError, ValidationError};
use crate::validation::WorkBudget;

/// The total of both. An entry that is in both is an error, because it would count twice, and so is a gap between two runs of one
/// sequence, because the result would look complete. The order of the two does not matter.
pub fn merge_totals<U: Clone + PartialEq>(
    a: &RunningTotal<U>,
    b: &RunningTotal<U>,
    budget: &mut WorkBudget,
) -> Result<RunningTotal<U>, CommonError> {
    let mut runs = a.runs.clone();
    for (sequence, theirs) in &b.runs {
        let run = match runs.get(sequence) {
            Some(ours) => joined(*ours, *theirs)?,
            None => *theirs,
        };
        runs.insert(sequence.clone(), run);
    }
    Ok(RunningTotal {
        total: a.total.plus(&b.total, budget)?,
        runs,
    })
}

fn joined(a: Run, b: Run) -> Result<Run, ValidationError> {
    let (first, second) = if a.first <= b.first { (a, b) } else { (b, a) };
    match first.next() {
        Some(next) if next == second.first => Ok(Run {
            first: first.first,
            count: first.count + second.count,
        }),
        Some(next) if next < second.first => Err(ValidationError::Missing),
        _ => Err(ValidationError::Conflict),
    }
}

#[cfg(test)]
mod tests {
    use super::super::incremental::tests::{place, total};
    use super::super::sum::tests::budget;
    use super::*;

    #[test]
    fn a_total_made_in_parts_is_the_total_made_at_once() {
        let whole = total("a", 1, &["12", "-5", "3"]);
        for cut in 0..3 {
            let values = ["12", "-5", "3"];
            let first = total("a", 1, &values[..cut]);
            let rest = total("a", 1 + cut as u64, &values[cut..]);
            for (x, y) in [(&first, &rest), (&rest, &first)] {
                let merged = merge_totals(x, y, &mut budget()).expect("fits");
                assert_eq!(merged, whole);
            }
        }
    }

    #[test]
    fn an_entry_in_both_and_an_entry_in_neither_are_different_errors() {
        let first = total("a", 1, &["12", "-5"]);
        let merge = |other| merge_totals(&first, &other, &mut budget());
        for overlapping in [first.clone(), total("a", 2, &["-5", "3"])] {
            assert_eq!(merge(overlapping), Err(ValidationError::Conflict.into()));
        }
        assert_eq!(
            merge(total("a", 4, &["3"])),
            Err(ValidationError::Missing.into())
        );
        let two_tills = merge(total("b", 1, &["7"])).expect("another sequence");
        assert_eq!(two_tills.count(), 3);
        assert_eq!(two_tills.next(&place("a", 0).sequence), Some(place("a", 3)));
    }
}
