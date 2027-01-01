//! Breaks read a page at a time. The older read stopped at 2,000 rows; a read that reached that limit says so rather than claiming
//! there are no more.

pub const LEGACY_WINDOW: usize = 2000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Coverage {
    All,
    LimitedTo(usize),
}

pub fn coverage(rows: usize) -> Coverage {
    if rows >= LEGACY_WINDOW {
        Coverage::LimitedTo(LEGACY_WINDOW)
    } else {
        Coverage::All
    }
}
