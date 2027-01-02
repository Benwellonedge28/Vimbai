//! Reopening a period: needs its own approval and the current state version. Late data arriving never reopens a period by
//! itself.

pub fn reopen(
    approved: bool,
    version: u32,
    expected: u32,
    _late_data_arrived: bool,
) -> Result<u32, String> {
    if !approved {
        return Err("Reopening needs its own approval.".into());
    }
    if version != expected {
        return Err("The period has changed since the approval was given.".into());
    }
    Ok(version + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_data_does_not_reopen() {
        assert!(reopen(false, 4, 4, true).is_err());
        assert_eq!(reopen(true, 4, 4, false).unwrap(), 5);
    }
}
