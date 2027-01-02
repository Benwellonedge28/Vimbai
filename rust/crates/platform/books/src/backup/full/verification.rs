//! Verifying a full backup: its container verifies as a whole.

use crate::verification::report;

pub fn verified(container: &[u8]) -> bool {
    report::verify(container)["trust"] == "verified"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn a_full_backup_container_verifies() {
        let (_, bytes) = sample_container();
        assert!(verified(&bytes));
        assert!(!verified(&bytes[2..]));
    }
}
