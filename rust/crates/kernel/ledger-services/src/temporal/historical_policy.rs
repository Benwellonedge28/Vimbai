//! The policy edition that applied when a thing happened, kept for reading it, whatever applies today.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyThen {
    pub name: String,
    pub edition: u64,
    pub from: String,
}

pub fn in_force_on<'a>(editions: &'a [PolicyThen], day: &str) -> Option<&'a PolicyThen> {
    editions
        .iter()
        .filter(|edition| edition.from.as_str() <= day)
        .max_by(|one, two| one.from.cmp(&two.from))
}
