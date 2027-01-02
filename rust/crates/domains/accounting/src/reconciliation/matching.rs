//! Matching: one eligible candidate is a match; several are shown as ambiguous. Sorting candidates in a stable order never
//! stands in for business evidence.

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome<'a> {
    Matched(&'a str),
    Ambiguous(Vec<&'a str>),
    Unpaired,
}

pub fn find<'a>(candidates: &[(&'a str, bool)]) -> Outcome<'a> {
    let eligible: Vec<&str> = candidates
        .iter()
        .filter(|(_, ok)| *ok)
        .map(|(id, _)| *id)
        .collect();
    match eligible.as_slice() {
        [one] => Outcome::Matched(one),
        [] => Outcome::Unpaired,
        _ => Outcome::Ambiguous(eligible),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_eligible_rows_are_ambiguous() {
        assert_eq!(
            find(&[("r1", true), ("r2", true)]),
            Outcome::Ambiguous(vec!["r1", "r2"])
        );
        assert_eq!(find(&[("r1", true), ("r2", false)]), Outcome::Matched("r1"));
        assert_eq!(find(&[]), Outcome::Unpaired);
    }
}
