//! Removable media. A staged backup resumes only onto the same recorded destination id; a drive with the same label is
//! not the same drive.

pub fn may_resume(recorded_id: &str, mounted_id: &str, _labels_match: bool) -> bool {
    recorded_id == mounted_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_label_is_not_the_same_drive() {
        assert!(!may_resume("usb-1a2b", "usb-9z8y", true));
        assert!(may_resume("usb-1a2b", "usb-1a2b", false));
    }
}
