//! What happens to a holiday on a day the business does not work anyway.

use crate::civil::Weekday;

/// The holiday's own day stays a holiday whatever is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    Never,
    /// Also kept on the next working day that is not a holiday. With a weekday, only a holiday on that weekday is.
    ToNext(Option<Weekday>),
    /// Also kept on the nearest such day, before or after. When both are as near, the one after.
    ToNearest,
}
