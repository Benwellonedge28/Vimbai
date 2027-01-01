//! How consistent a read was. Asking for a snapshot is not getting one; the level obtained is what the store reports.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    None,
    ReadCommitted,
    Snapshot,
}

pub fn obtained(asked: Level, store_supports: Level) -> Level {
    asked.min(store_supports)
}
