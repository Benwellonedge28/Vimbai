//! The positions a snapshot covers: after its start, up to and including its end.

pub fn holds(after: u64, through: u64, position: u64) -> bool {
    after < position && position <= through
}
