//! An account's lifecycle: creation, activation, deactivation, archival and whether it may ever be deleted. Each change
//! names the account revision it expects and an explicit effective date.

pub mod activation;
pub mod archival;
pub mod creation;
pub mod deactivation;
pub mod deletion_eligibility;

pub fn change(
    current_revision: u32,
    expected_revision: u32,
    effective_on: Option<&str>,
) -> Result<u32, String> {
    if current_revision != expected_revision {
        return Err(format!(
            "The account is at revision {current_revision}, not {expected_revision}."
        ));
    }
    effective_on.ok_or("A change needs an effective date.")?;
    Ok(current_revision + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_names_its_revision_and_date() {
        assert_eq!(change(2, 2, Some("2027-02-01")).unwrap(), 3);
        assert!(change(2, 1, Some("2027-02-01")).is_err());
        assert!(change(2, 2, None).is_err());
    }
}
