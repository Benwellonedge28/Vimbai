//! A parent Book and its children, such as a company and its branches. The link is bound to both Books and only counts
//! once applied and verified.

use super::relation::Relation;
use super::relation_type::RelationType;
use crate::contracts::Stage;
use crate::foundation::identity::BookId;

/// The children a parent has now.
pub fn children<'a>(
    relations: &'a [Relation],
    parent: &BookId,
    verified: impl Fn(&Relation) -> bool,
) -> Vec<&'a BookId> {
    relations
        .iter()
        .filter(|one| {
            one.kind == RelationType::ParentChild
                && &one.from == parent
                && one.stage == Stage::Applied
                && verified(one)
        })
        .map(|one| &one.to)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_applied_links_make_children() {
        let parent = BookId::parse("co").unwrap();
        let link = |to: &str, stage| Relation {
            from: parent.clone(),
            to: BookId::parse(to).unwrap(),
            kind: RelationType::ParentChild,
            stage,
        };
        let relations = [
            link("branch-1", Stage::Applied),
            link("branch-2", Stage::Planned),
        ];
        assert_eq!(children(&relations, &parent, |_| true).len(), 1);
        assert!(children(&relations, &parent, |_| false).is_empty());
    }
}
