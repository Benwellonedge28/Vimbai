//! The records a finding concerns, by id, with those the reader may not see left out and counted.

pub fn visible(records: &[String], may_see: impl Fn(&str) -> bool) -> (Vec<String>, usize) {
    let shown: Vec<String> = records.iter().filter(|id| may_see(id)).cloned().collect();
    let hidden = records.len() - shown.len();
    (shown, hidden)
}
