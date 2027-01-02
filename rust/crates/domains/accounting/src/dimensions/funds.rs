//! The fund dimension: restricted or unrestricted comes from the authorised fund classification. Other dimensions cannot
//! stand in for it, and tagging a report line with a fund creates no receipt.

#[derive(Debug, PartialEq, Eq)]
pub enum FundClass {
    Restricted,
    Unrestricted,
}

pub fn class(authorised: Option<bool>) -> Result<FundClass, String> {
    match authorised {
        Some(true) => Ok(FundClass::Restricted),
        Some(false) => Ok(FundClass::Unrestricted),
        None => Err("The fund has no authorised classification.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_class_needs_authority() {
        assert!(class(None).is_err());
        assert_eq!(class(Some(true)).unwrap(), FundClass::Restricted);
    }
}
