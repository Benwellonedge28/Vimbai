//! Each mirror line is on the same account as its original line. Another account with the same balance is not the same account.

use crate::model::line::Line;

pub fn same_account(original: &Line, mirror: &Line) -> bool {
    original.account == mirror.account
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::line;

    #[test]
    fn a_mirror_on_another_account_does_not_bind() {
        assert!(same_account(
            &line("1", "cash", "5", "0"),
            &line("1", "cash", "0", "5")
        ));
        assert!(!same_account(
            &line("1", "cash", "5", "0"),
            &line("1", "bank", "0", "5")
        ));
    }
}
