//! What to do when a month has no such day.

/// There is no 31 February. Whoever counts months says what they want, because contracts differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonthEnd {
    /// The last day the month has.
    Last,
    /// As `Last`, and from the last day of one month to the last day of another: a month after 28 February is 31 March.
    Keep,
    /// An error.
    Refuse,
}
