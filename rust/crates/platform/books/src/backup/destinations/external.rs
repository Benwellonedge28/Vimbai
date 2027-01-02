//! External storage. Seeing that it is available is an observation about the destination, not proof any backup was
//! written there.

pub fn backup_proven(_available: bool, receipt_for_backup: bool) -> bool {
    receipt_for_backup
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_is_not_a_backup() {
        assert!(!backup_proven(true, false));
    }
}
