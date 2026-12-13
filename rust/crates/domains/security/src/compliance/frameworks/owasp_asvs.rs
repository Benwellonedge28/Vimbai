//! Accept version-qualified ASVS references for the assessed server and its controls.

use super::{numeric_path, Surface};

pub(super) fn admits(reference: &str, surface: Surface) -> bool {
    !matches!(surface, Surface::Mobile | Surface::Delivery)
        && reference
            .strip_prefix("v5.0.0-")
            .is_some_and(|id| numeric_path(id, 3, 3))
}
