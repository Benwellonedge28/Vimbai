//! A control account and the members it carries, named one by one, with the role that keeps them. Members that reached the
//! comparison without a mapping are reported, never added in.

use crate::control_accounts::reference::ControlRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relationship {
    pub control: ControlRef,
    pub owner_role: String,
    pub members: Vec<String>,
}

impl Relationship {
    pub fn unmapped<'a>(&self, offered: &[&'a str]) -> Vec<&'a str> {
        offered
            .iter()
            .copied()
            .filter(|member| !self.members.iter().any(|kept| kept == member))
            .collect()
    }
}
