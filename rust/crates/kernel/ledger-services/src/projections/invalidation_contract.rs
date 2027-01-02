//! Invalidating a generation: it is no longer served as current, and it is kept for reading what it said.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generation {
    pub number: u64,
    pub current: bool,
    pub invalidated: bool,
}

pub fn invalidate(generation: &Generation) -> Generation {
    Generation {
        current: false,
        invalidated: true,
        ..generation.clone()
    }
}
