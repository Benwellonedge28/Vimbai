//! Completing a reconciliation: every exception is resolved or explicitly accepted, and the exact cut has a recorded
//! approval.

pub fn complete(exceptions: &[(bool, bool)], approval_for_cut: bool) -> Result<(), String> {
    if exceptions
        .iter()
        .any(|(resolved, accepted)| !resolved && !accepted)
    {
        return Err("An exception is neither resolved nor accepted.".into());
    }
    if !approval_for_cut {
        return Err("The cut has no recorded approval.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_exceptions_block_completion() {
        assert!(complete(&[(true, false), (false, true)], true).is_ok());
        assert!(complete(&[(false, false)], true).is_err());
        assert!(complete(&[], false).is_err());
    }
}
