//! Which control account a member is kept under: the member's own record says so. A member with no control account is reported as
//! unmapped, not quietly left out.

use crate::subsidiary_ledgers::reader::Member;

pub fn unmapped(members: &[Member]) -> Vec<&str> {
    members
        .iter()
        .filter(|member| member.control_account.trim().is_empty())
        .map(|member| member.id.as_str())
        .collect()
}

pub fn under<'a>(members: &'a [Member], control: &str) -> Vec<&'a Member> {
    members
        .iter()
        .filter(|member| member.control_account == control)
        .collect()
}
