//! The edition of the state map a move was made under, kept with the move so an old history still reads.

use crate::lifecycle::state_catalogue::EDITION;

pub fn current() -> u64 {
    EDITION
}
