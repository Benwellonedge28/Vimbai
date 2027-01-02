//! Intercompany matching: needs the exact relationship and member transaction identity. Several candidates that could
//! match stay ambiguous.

#[derive(Debug, PartialEq, Eq)]
pub enum Match<'a> {
    One(&'a str),
    None,
    Ambiguous(Vec<&'a str>),
}

pub fn find<'a>(candidates: &[(&'a str, &str)], relationship: &str) -> Match<'a> {
    let found: Vec<&str> = candidates
        .iter()
        .filter(|(_, held)| *held == relationship)
        .map(|(id, _)| *id)
        .collect();
    match found.as_slice() {
        [one] => Match::One(one),
        [] => Match::None,
        _ => Match::Ambiguous(found),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_candidates_stay_ambiguous() {
        assert_eq!(
            find(&[("t1", "a-b"), ("t2", "a-b")], "a-b"),
            Match::Ambiguous(vec!["t1", "t2"])
        );
        assert_eq!(find(&[("t1", "a-b")], "a-b"), Match::One("t1"));
    }
}
