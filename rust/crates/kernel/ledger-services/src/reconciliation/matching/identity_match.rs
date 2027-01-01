//! Partners by the id one source carries for the other's row. A matching description is never taken for a matching id.

use crate::reconciliation::matching::candidate::Row;

pub fn candidates<'a>(row: &Row, open: &[&'a Row]) -> Vec<&'a Row> {
    let Some(wanted) = row.source_id.as_deref() else {
        return Vec::new();
    };
    open.iter()
        .copied()
        .filter(|other| other.id == wanted)
        .collect()
}
