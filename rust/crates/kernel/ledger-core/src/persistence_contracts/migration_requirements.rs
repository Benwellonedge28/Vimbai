//! Before readers or writers move to a new store, every record is compared between the two: identity, exact values and links to other
//! records. Equal totals are not enough; a record pointing at another parent is a mismatch.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copied {
    pub amount: String,
    pub parent: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Mismatch {
    Missing(String),
    Value(String),
    Link(String),
}

pub fn compare_stores(
    source: &BTreeMap<String, Copied>,
    destination: &BTreeMap<String, Copied>,
) -> Vec<Mismatch> {
    let mut out = Vec::new();
    for (id, one) in source {
        match destination.get(id) {
            None => out.push(Mismatch::Missing(id.clone())),
            Some(other) if other.amount != one.amount => out.push(Mismatch::Value(id.clone())),
            Some(other) if other.parent != one.parent => out.push(Mismatch::Link(id.clone())),
            Some(_) => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_amount_under_another_parent_is_a_link_mismatch() {
        let source = BTreeMap::from([(
            "r1".to_owned(),
            Copied {
                amount: "100".into(),
                parent: Some("p1".into()),
            },
        )]);
        let moved = BTreeMap::from([(
            "r1".to_owned(),
            Copied {
                amount: "100".into(),
                parent: Some("p2".into()),
            },
        )]);
        assert_eq!(
            compare_stores(&source, &moved),
            vec![Mismatch::Link("r1".into())]
        );
        assert!(compare_stores(&source, &source).is_empty());
        assert_eq!(
            compare_stores(&source, &BTreeMap::new()),
            vec![Mismatch::Missing("r1".into())]
        );
    }
}
