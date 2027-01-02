//! Personal reporting: a configured view for one person, never called a company or regulatory filing. It does not change
//! what the ledger says.

pub fn label(configured: bool) -> Result<&'static str, String> {
    if configured {
        Ok("Personal financial statement (not a filing)")
    } else {
        Err("The personal view has not been configured.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_personal_view_is_labelled_as_such() {
        assert!(label(true).unwrap().contains("not a filing"));
        assert!(label(false).is_err());
    }
}
