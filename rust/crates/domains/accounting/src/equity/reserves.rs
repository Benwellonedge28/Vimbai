//! Reserves: the classification and the authorised basis for any change are pinned, and the historical scope is kept.

pub struct ReserveChange<'a> {
    pub reserve: &'a str,
    pub basis: Option<&'a str>,
    pub authorised: bool,
}

pub fn allowed(change: &ReserveChange) -> Result<(), String> {
    if change.basis.is_none() || !change.authorised {
        return Err(format!(
            "A change to {} needs an authorised basis.",
            change.reserve
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_changes_need_authority() {
        assert!(allowed(&ReserveChange {
            reserve: "revaluation",
            basis: Some("board minute 12"),
            authorised: true
        })
        .is_ok());
        assert!(allowed(&ReserveChange {
            reserve: "revaluation",
            basis: None,
            authorised: true
        })
        .is_err());
    }
}
