//! Cross-statement links: a figure in one statement matches another when they come from the same source facts, not merely
//! when the displayed totals are equal.

use std::collections::BTreeSet;

use super::super::Line;

pub fn linked(a: &Line, b: &Line) -> bool {
    let left: BTreeSet<&String> = a.sources.iter().collect();
    let right: BTreeSet<&String> = b.sources.iter().collect();
    a.figure == b.figure && left == right
}

#[cfg(test)]
mod tests {
    use super::super::super::Figure;
    use super::*;

    #[test]
    fn equal_totals_from_different_facts_do_not_link() {
        let profit = Line {
            name: "Profit".into(),
            figure: Figure::money("75"),
            sources: vec!["e1".into(), "e2".into()],
        };
        let in_equity = Line {
            name: "Result for the year".into(),
            figure: Figure::money("75"),
            sources: vec!["e2".into(), "e1".into()],
        };
        let coincidence = Line {
            sources: vec!["e9".into()],
            ..in_equity.clone()
        };
        assert!(linked(&profit, &in_equity));
        assert!(!linked(&profit, &coincidence));
    }
}
