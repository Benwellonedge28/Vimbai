//! Each side's outcome, as that side says.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideOutcome {
    Committed,
    Refused,
    Pending,
    Unknown,
}
