//! Accept continuity management clause references for continuity controls.

use super::{numeric_path, Surface};

pub(super) fn admits(reference: &str, surface: Surface) -> bool {
    surface == Surface::Continuity
        && matches!(
            reference.split('.').next(),
            Some("4" | "5" | "6" | "7" | "8" | "9" | "10")
        )
        && numeric_path(reference, 1, 4)
}
