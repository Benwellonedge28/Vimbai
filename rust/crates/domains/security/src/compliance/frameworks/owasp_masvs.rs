//! Admit mobile application controls scoped to their reviewed MASVS category.

use super::{numeric_path, Surface};

pub(super) fn admits(reference: &str, surface: Surface) -> bool {
    let Some((category, index)) = reference.rsplit_once('-') else {
        return false;
    };
    let permitted = match category {
        "MASVS-PRIVACY" => matches!(surface, Surface::Mobile | Surface::Privacy),
        "MASVS-AUTH" => matches!(surface, Surface::Mobile | Surface::Access),
        "MASVS-STORAGE" | "MASVS-CRYPTO" | "MASVS-NETWORK" | "MASVS-PLATFORM" | "MASVS-CODE"
        | "MASVS-RESILIENCE" => surface == Surface::Mobile,
        _ => false,
    };
    permitted && numeric_path(index, 1, 1)
}
