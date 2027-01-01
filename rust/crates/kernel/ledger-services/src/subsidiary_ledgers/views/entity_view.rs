//! One member, by its id, and nothing of the others.

use crate::subsidiary_ledgers::reader::Member;

pub fn entity<'a>(members: &'a [Member], id: &str) -> Option<&'a Member> {
    members.iter().find(|member| member.id == id)
}
