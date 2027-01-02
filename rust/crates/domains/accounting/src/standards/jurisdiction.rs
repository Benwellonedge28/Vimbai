//! Jurisdiction: reporting obligations come from effective, authoritative jurisdiction mappings, and old identifiers are
//! kept. Where a device is, its language or its currency never decides a reporting obligation by itself.

pub struct Mapping {
    pub entity: String,
    pub jurisdiction: String,
    pub from: String,
    pub until: Option<String>,
    pub authority: String,
}

pub fn jurisdiction<'a>(
    mappings: &'a [Mapping],
    entity: &str,
    on: &str,
    _device_locale: &str,
    _currency: &str,
) -> Option<&'a str> {
    mappings
        .iter()
        .find(|mapping| {
            mapping.entity == entity
                && !mapping.authority.is_empty()
                && mapping.from.as_str() <= on
                && mapping.until.as_deref().is_none_or(|until| on < until)
        })
        .map(|mapping| mapping.jurisdiction.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_and_currency_do_not_decide() {
        let mappings = vec![
            Mapping {
                entity: "book-b".into(),
                jurisdiction: "ZW".into(),
                from: "2020-01-01".into(),
                until: Some("2027-01-01".into()),
                authority: "registry".into(),
            },
            Mapping {
                entity: "book-b".into(),
                jurisdiction: "PT".into(),
                from: "2027-01-01".into(),
                until: None,
                authority: "registry".into(),
            },
        ];
        assert_eq!(
            jurisdiction(&mappings, "book-b", "2026-06-30", "pt-PT", "EUR"),
            Some("ZW")
        );
        assert_eq!(
            jurisdiction(&mappings, "book-b", "2027-03-01", "en-ZW", "USD"),
            Some("PT")
        );
        assert_eq!(
            jurisdiction(&mappings, "book-c", "2027-03-01", "pt-PT", "EUR"),
            None
        );
    }
}
