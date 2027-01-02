//! How complete a ledger read was: all of it, all the caller may see, cut by a gap, or not read at all. Said apart from its count and
//! its total, which mean nothing without it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerCoverage {
    Complete,
    /// Complete for what the caller may see; other accounts were left out by their scope.
    PartiallyAuthorised,
    /// Lines after a point could not be read.
    Gap {
        after: usize,
    },
    Unavailable,
}
