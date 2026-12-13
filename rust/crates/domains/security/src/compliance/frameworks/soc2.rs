//! Recognise selected Trust Services Criteria categories and criterion identifiers.

use super::{numeric_path, Surface};

pub(super) fn admits(reference: &str, surface: Surface) -> bool {
    let Some((category, _)) = reference.split_once('.') else {
        return false;
    };
    let prefix = category.trim_end_matches(|digit: char| digit.is_ascii_digit());
    let permitted = match prefix {
        "CC" => true,
        "A" => surface == Surface::Continuity,
        "PI" => surface == Surface::Integrity,
        "C" => matches!(surface, Surface::Privacy | Surface::Integrity),
        "P" => matches!(
            surface,
            Surface::Privacy | Surface::Access | Surface::Mobile
        ),
        _ => false,
    };
    permitted && numeric_path(&reference[prefix.len()..], 2, 3)
}
