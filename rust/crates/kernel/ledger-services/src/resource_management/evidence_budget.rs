//! Evidence fetched within a limit; a required piece left out keeps the result from its grade.

pub fn fits(required: usize, limit: usize) -> bool {
    required <= limit
}
