//! Every row of a projection read together comes from the same generation.

use crate::projections::projection_reference::ProjectionRef;

pub fn one_generation(rows: &[ProjectionRef]) -> bool {
    rows.windows(2)
        .all(|pair| pair[0].generation == pair[1].generation)
}
