//! Books kept side by side, such as a household and a member's own Book. Shown together, kept apart.

use super::relation::Relation;
use super::relation_type::RelationType;
use crate::contracts::Stage;
use crate::foundation::identity::BookId;

pub fn related<'a>(relations: &'a [Relation], book: &BookId) -> Vec<&'a BookId> {
    relations
        .iter()
        .filter(|one| one.kind == RelationType::Related && one.stage == Stage::Applied)
        .filter_map(|one| {
            if &one.from == book {
                Some(&one.to)
            } else if &one.to == book {
                Some(&one.from)
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relation_is_seen_from_both_sides() {
        let (a, b) = (BookId::parse("a").unwrap(), BookId::parse("b").unwrap());
        let relations = [Relation {
            from: a.clone(),
            to: b.clone(),
            kind: RelationType::Related,
            stage: Stage::Applied,
        }];
        assert_eq!(related(&relations, &a), [&b]);
        assert_eq!(related(&relations, &b), [&a]);
    }
}
