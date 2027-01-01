//! The source's head, from the source itself, compared only within the same generation's numbering.

pub fn comparable(source_generation: u64, projection_generation: u64) -> bool {
    source_generation == projection_generation
}
