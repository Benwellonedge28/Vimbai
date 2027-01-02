//! What a snapshot covered: a gap, rows withheld and an expired snapshot are three different shortfalls.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shortfall {
    Gap { from: u64, to: u64 },
    Withheld(usize),
    Expired,
}
