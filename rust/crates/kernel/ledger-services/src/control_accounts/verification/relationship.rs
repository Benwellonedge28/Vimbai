//! The members compared are the ones the relationship names, member by member, from both sides.

use crate::control_accounts::relationship::Relationship;

pub fn same_members(relationship: &Relationship, compared: &[&str]) -> bool {
    let mut named: Vec<&str> = relationship.members.iter().map(String::as_str).collect();
    let mut compared = compared.to_vec();
    named.sort_unstable();
    compared.sort_unstable();
    named == compared
}
