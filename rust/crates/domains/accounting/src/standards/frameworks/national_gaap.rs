//! National GAAP packages: one is switched on only by authoritative, versioned configuration with a documented scope,
//! never inferred from locale or currency.

pub mod local_requirements;
pub mod registry;

pub fn enabled(configured_package: Option<&str>, _locale: &str, _currency: &str) -> Option<String> {
    configured_package.map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_does_not_pick_a_package() {
        assert_eq!(enabled(None, "pt-PT", "EUR"), None);
        assert_eq!(
            enabled(Some("snc-2026"), "en-US", "USD").as_deref(),
            Some("snc-2026")
        );
    }
}
