//! Accept ISMS clause identifiers and normative Annex A control references.

use super::{numeric_path, Surface};

pub(super) fn admits(reference: &str, _surface: Surface) -> bool {
    if let Some(annex) = reference.strip_prefix("A.") {
        let chapter = annex.split('.').next();
        return matches!(chapter, Some("5" | "6" | "7" | "8")) && numeric_path(annex, 2, 2);
    }
    matches!(
        reference.split('.').next(),
        Some("4" | "5" | "6" | "7" | "8" | "9" | "10")
    ) && numeric_path(reference, 1, 4)
}
