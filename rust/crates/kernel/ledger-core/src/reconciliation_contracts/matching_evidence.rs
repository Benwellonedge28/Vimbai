//! Matching a bank line to ledger entries. When more than one candidate has the same amount, the match is ambiguous and waits for
//! someone to decide; the amount alone never picks one.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Match {
    One(String),
    Ambiguous(Vec<String>),
    None,
}

pub fn match_amount(amount: &Money, candidates: &[(String, Money)]) -> Match {
    let hits: Vec<String> = candidates
        .iter()
        .filter(|(_, one)| one == amount)
        .map(|(id, _)| id.clone())
        .collect();
    match hits.len() {
        0 => Match::None,
        1 => Match::One(hits[0].clone()),
        _ => Match::Ambiguous(hits),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_equal_candidates_are_left_for_someone_to_decide() {
        let m = |text: &str| Money::parse(text).unwrap();
        let candidates = [
            ("e1".to_owned(), m("50")),
            ("e2".to_owned(), m("50")),
            ("e3".to_owned(), m("20")),
        ];
        assert_eq!(
            match_amount(&m("50"), &candidates),
            Match::Ambiguous(vec!["e1".into(), "e2".into()])
        );
        assert_eq!(match_amount(&m("20"), &candidates), Match::One("e3".into()));
        assert_eq!(match_amount(&m("1"), &candidates), Match::None);
    }
}
