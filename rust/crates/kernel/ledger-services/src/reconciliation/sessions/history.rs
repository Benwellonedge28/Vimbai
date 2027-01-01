//! A session's history: each step appended, none overwritten, so a person's decision keeps its own time.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub at: String,
    pub what: String,
    pub decision: Option<String>,
}

pub fn append(history: &[Step], step: Step) -> Vec<Step> {
    let mut next = history.to_vec();
    next.push(step);
    next
}
