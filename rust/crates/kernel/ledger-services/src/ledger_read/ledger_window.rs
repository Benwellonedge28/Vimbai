//! The days a ledger covers: from the first day, included, to the last, included, at a recording cut. The opening position is where
//! the account stood at the end of the day before the first.

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Window {
    pub from: Option<String>,
    pub until: Option<String>,
    pub recorded_by: Option<String>,
}

impl Window {
    pub fn days(from: &str, until: &str) -> Self {
        Self {
            from: Some(from.to_owned()),
            until: Some(until.to_owned()),
            recorded_by: None,
        }
    }
}
