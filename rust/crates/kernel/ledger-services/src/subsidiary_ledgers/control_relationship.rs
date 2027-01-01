//! A control account and the members kept under it. Equal totals do not prove the relationship; the mapping does, member by member.

use crate::subsidiary_ledgers::reader::Member;
use crate::subsidiary_ledgers::relationship::{under, unmapped};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relationship {
    pub control: String,
    pub members: Vec<String>,
    pub unmapped: Vec<String>,
}

pub fn of(control: &str, members: &[Member]) -> Relationship {
    Relationship {
        control: control.to_owned(),
        members: under(members, control)
            .iter()
            .map(|member| member.id.clone())
            .collect(),
        unmapped: unmapped(members).into_iter().map(str::to_owned).collect(),
    }
}
