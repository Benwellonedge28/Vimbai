//! Each side of a comparison needs what it was read from. A control figure alone does not vouch for the members.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sides {
    pub control_sources: Vec<String>,
    pub member_sources: Vec<String>,
}

impl Sides {
    pub fn both_evidenced(&self) -> bool {
        !self.control_sources.is_empty() && !self.member_sources.is_empty()
    }
}
