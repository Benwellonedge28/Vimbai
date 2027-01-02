//! Whether a backup can be recovered: its bytes were checked and an isolated restore from it succeeded. Whether the
//! restored Book may then be made live is a separate question.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recoverability {
    pub bytes_checked: bool,
    pub isolated_restore_succeeded: bool,
}

impl Recoverability {
    pub fn recoverable(self) -> bool {
        self.bytes_checked && self.isolated_restore_succeeded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_bytes_alone_are_not_recoverable() {
        assert!(!Recoverability {
            bytes_checked: true,
            isolated_restore_succeeded: false
        }
        .recoverable());
        assert!(Recoverability {
            bytes_checked: true,
            isolated_restore_succeeded: true
        }
        .recoverable());
    }
}
