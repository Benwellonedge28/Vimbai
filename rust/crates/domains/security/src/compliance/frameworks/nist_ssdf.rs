//! Accept versioned SSDF practice or task references for software delivery.

use super::{numeric_path, Surface};

pub(super) fn admits(reference: &str, surface: Surface) -> bool {
    let Some((group, task)) = reference.split_once('.') else {
        return false;
    };
    matches!(surface, Surface::Delivery | Surface::Continuity)
        && matches!(group, "PO" | "PS" | "PW" | "RV")
        && numeric_path(task, 1, 2)
}
