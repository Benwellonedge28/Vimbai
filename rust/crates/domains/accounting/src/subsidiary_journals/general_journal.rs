//! The subsidiary general journal: the journal type, scope and exactly balanced lines are checked before anything goes to
//! Ledger Services. Nothing is approved by default.

use vimbai_common::Money;

pub fn check(
    journal_type: Option<&str>,
    scope: Option<&str>,
    lines: &[Money],
    approved: bool,
) -> Result<(), String> {
    journal_type.ok_or("The journal type is not stated.")?;
    scope.ok_or("The scope is not stated.")?;
    if !lines
        .iter()
        .fold(Money::zero(), |sum, line| sum.plus(line))
        .is_zero()
        || lines.is_empty()
    {
        return Err("The lines do not balance.".into());
    }
    if !approved {
        return Err("The entry is not approved.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_approved_by_default() {
        let money = |text: &str| Money::parse(text).unwrap();
        let lines = [money("50"), money("-50")];
        assert!(check(Some("general"), Some("book-b"), &lines, false).is_err());
        assert!(check(Some("general"), Some("book-b"), &lines, true).is_ok());
        assert!(check(Some("general"), Some("book-b"), &[money("50")], true).is_err());
    }
}
