//! How sure a date in another calendar is.

/// Whether the day can still turn out to be another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certainty {
    /// The calendar is a rule, so the day is the day.
    ByRule,
    /// A published list says so. In some places the day is announced and can be a day earlier or later.
    Published,
    /// Worked out by a rule, although the month begins when the new moon is seen. The day can be one or two days earlier or later.
    Expected,
}

impl Certainty {
    pub fn code(self) -> &'static str {
        match self {
            Self::ByRule => "by_rule",
            Self::Published => "published",
            Self::Expected => "expected",
        }
    }

    pub fn can_differ(self) -> bool {
        self != Self::ByRule
    }
}
