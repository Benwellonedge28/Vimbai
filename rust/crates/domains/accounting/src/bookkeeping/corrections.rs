//! Corrections in bookkeeping: a new linked event with its reason and approved scope. A prior posting or source receipt is
//! never altered.

pub struct CorrectionEvent<'a> {
    pub corrects: &'a str,
    pub reason: &'a str,
    pub scope: &'a str,
}

pub fn correct<'a>(
    corrects: &'a str,
    reason: Option<&'a str>,
    scope: Option<&'a str>,
) -> Result<CorrectionEvent<'a>, String> {
    Ok(CorrectionEvent {
        corrects,
        reason: reason.ok_or("A correction needs a reason.")?,
        scope: scope.ok_or("A correction needs an approved scope.")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_correction_is_a_new_event() {
        assert_eq!(
            correct("je-4", Some("wrong account"), Some("line 2"))
                .unwrap()
                .corrects,
            "je-4"
        );
        assert!(correct("je-4", None, Some("line 2")).is_err());
    }
}
