//! Segregation of duties: where policy requires it, the preparer and the approver are different, independently authorised
//! identities. Different display names are not enough.

pub struct Party<'a> {
    pub id: &'a str,
    pub display_name: &'a str,
    pub independently_authorised: bool,
}

pub fn segregated(preparer: &Party, approver: &Party) -> Result<(), String> {
    if preparer.id == approver.id {
        return Err("The same identity prepared and approved it.".into());
    }
    if !approver.independently_authorised {
        return Err(format!(
            "{} has no evidence of independent authority.",
            approver.id
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_renamed_label_does_not_make_a_second_approver() {
        let preparer = Party {
            id: "u-1",
            display_name: "Clerk",
            independently_authorised: true,
        };
        let same_person = Party {
            id: "u-1",
            display_name: "Reviewer",
            independently_authorised: true,
        };
        assert!(segregated(&preparer, &same_person).is_err());
        let other = Party {
            id: "u-2",
            display_name: "Reviewer",
            independently_authorised: false,
        };
        assert!(segregated(&preparer, &other).is_err());
        assert!(segregated(
            &preparer,
            &Party {
                independently_authorised: true,
                ..other
            }
        )
        .is_ok());
    }
}
