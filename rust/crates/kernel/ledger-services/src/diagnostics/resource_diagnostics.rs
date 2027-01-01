//! Which limit was reached, in plain words.

use crate::resource_management::exhaustion::Exhausted;

pub fn says(exhausted: &Exhausted) -> String {
    match exhausted {
        Exhausted::Steps { after } => format!("stopped after {after} steps; ask again to carry on"),
        Exhausted::Bytes { after } => format!("stopped after {after} rows to stay within memory"),
        Exhausted::Rows { returned } => format!("returned {returned} rows; there are more"),
    }
}
