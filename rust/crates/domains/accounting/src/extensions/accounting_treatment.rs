//! Treatment providers: an approved provider's result is mapped to Accounting's own intent meaning. The provider never
//! gets to write a journal; what comes back is a class pair that Accounting's engine turns into a candidate.

use std::collections::BTreeMap;

use super::ProviderAnswer;

/// Accounting's meaning for a provider's result code, or why there is none.
pub fn map(
    answer: &ProviderAnswer<String>,
    meanings: &BTreeMap<&str, (&str, &str)>,
) -> Result<(String, String), String> {
    let code = answer.qualified.as_deref().ok_or_else(|| {
        format!(
            "{} left this unresolved: {}.",
            answer.from.provider,
            answer.unresolved.join(", ")
        )
    })?;
    meanings
        .get(code)
        .map(|(debit, credit)| ((*debit).to_owned(), (*credit).to_owned()))
        .ok_or_else(|| format!("{code} has no accounting meaning here."))
}

#[cfg(test)]
mod tests {
    use super::super::ProviderRef;
    use super::*;

    #[test]
    fn a_provider_result_becomes_accounting_meaning() {
        let from = ProviderRef {
            provider: "p".into(),
            revision: "r".into(),
            purpose: "treatment".into(),
        };
        let meanings = BTreeMap::from([("LEASE_ROU", ("right_of_use_asset", "lease_liability"))]);
        assert_eq!(
            map(
                &ProviderAnswer {
                    from: from.clone(),
                    qualified: Some("LEASE_ROU".into()),
                    unresolved: vec![]
                },
                &meanings
            )
            .unwrap()
            .0,
            "right_of_use_asset"
        );
        assert!(map(
            &ProviderAnswer {
                from: from.clone(),
                qualified: Some("POST_NOW".into()),
                unresolved: vec![]
            },
            &meanings
        )
        .is_err());
        assert!(map(
            &ProviderAnswer {
                from,
                qualified: None,
                unresolved: vec!["term".into()]
            },
            &meanings
        )
        .is_err());
    }
}
