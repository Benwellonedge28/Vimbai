//! The edition of a relationship in use on a day. None in use and more than one in use are different answers.

use crate::control_accounts::relationship_version::RelationshipVersion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InUse<'a> {
    One(&'a RelationshipVersion),
    None,
    Ambiguous(Vec<u64>),
}

pub fn on<'a>(versions: &'a [RelationshipVersion], day: &str) -> InUse<'a> {
    let found: Vec<&RelationshipVersion> = versions
        .iter()
        .filter(|version| version.in_use_on(day))
        .collect();
    match found.as_slice() {
        [] => InUse::None,
        [one] => InUse::One(one),
        many => InUse::Ambiguous(many.iter().map(|version| version.edition).collect()),
    }
}
