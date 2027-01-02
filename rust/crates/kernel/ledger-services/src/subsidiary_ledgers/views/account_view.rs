//! The members kept under one control account, with the account and each member named apart.

use crate::subsidiary_ledgers::reader::Member;
use crate::subsidiary_ledgers::relationship::under;

pub fn account(members: &[Member], control: &str) -> Vec<(String, String)> {
    under(members, control)
        .iter()
        .map(|member| (control.to_owned(), member.id.clone()))
        .collect()
}
