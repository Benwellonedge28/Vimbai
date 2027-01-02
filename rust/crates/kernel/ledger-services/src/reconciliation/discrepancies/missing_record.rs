//! A row expected and not found. It is called missing only when the whole range was read; rows withheld or unreadable stay unknown.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Absence {
    Missing(String),
    Unknown(String),
}

pub fn of(id: &str, range_read_whole: bool) -> Absence {
    if range_read_whole {
        Absence::Missing(id.to_owned())
    } else {
        Absence::Unknown(id.to_owned())
    }
}
