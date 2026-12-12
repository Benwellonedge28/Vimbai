//! Accept privacy management clauses and explicitly reviewed annex references.

use super::{numeric_path, Surface};

pub(super) fn admits(reference: &str, surface: Surface) -> bool {
    if matches!(surface, Surface::Continuity | Surface::Delivery) {
        return false;
    }
    if let Some((prefix, clause)) = reference.split_once('.') {
        if matches!(prefix, "A" | "B") {
            return numeric_path(clause, 1, 4);
        }
    }
    numeric_path(reference, 1, 4)
}
