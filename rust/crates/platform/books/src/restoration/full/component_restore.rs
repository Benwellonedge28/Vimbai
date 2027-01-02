//! Replaying each component at its recorded cut, matched by its id. A component that is not matched by id is not
//! restored, even if the number of rows looks right.

use std::collections::BTreeMap;

pub fn replay<'a>(
    recorded: &'a BTreeMap<String, i64>,
    authorised: &[&str],
) -> (Vec<(&'a str, i64)>, Vec<&'a str>) {
    let mut done = Vec::new();
    let mut skipped = Vec::new();
    for (component, cut) in recorded {
        if authorised.contains(&component.as_str()) {
            done.push((component.as_str(), *cut));
        } else {
            skipped.push(component.as_str());
        }
    }
    (done, skipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_authorised_matched_components_replay() {
        let recorded: BTreeMap<String, i64> =
            [("ledger".into(), 40), ("payroll".into(), 38)].into();
        let (done, skipped) = replay(&recorded, &["ledger"]);
        assert_eq!(done, [("ledger", 40)]);
        assert_eq!(skipped, ["payroll"]);
    }
}
