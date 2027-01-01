//! A measurement with what it measured: the rows, the shape of the data, warm or cold, and the time. A time alone is not evidence.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measured {
    pub what: String,
    pub rows: usize,
    pub warm: bool,
    pub micros: u128,
}
