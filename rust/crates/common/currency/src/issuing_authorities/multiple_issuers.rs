//! All the issuers of a currency.

use super::Issuance;
use crate::identity::CurrencyId;
use crate::registry::CurrencyRegistry;

impl CurrencyRegistry {
    /// A currency may have several, as the pound has. Empty when none is recorded, which does not mean that it has none.
    pub fn issuers_of<'a>(
        &'a self,
        currency: &'a CurrencyId,
    ) -> impl Iterator<Item = &'a Issuance> + 'a {
        self.issuances()
            .iter()
            .filter(move |one| one.currency == *currency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn a_currency_may_have_several_issuers_or_none_on_record() {
        let issuers = |id: &str| -> Vec<&str> {
            let id = CurrencyId::parse(id).expect("an identity");
            let all = bundled().issuances().iter();
            all.filter(|one| one.currency == id)
                .map(|one| one.authority.name())
                .collect()
        };
        assert_eq!(issuers("iso4217/ZWG"), ["Reserve Bank of Zimbabwe"]);
        assert_eq!(issuers("historical/ZWD"), ["Reserve Bank of Zimbabwe"]);
        assert!(issuers("iso4217/HKD").len() > 1);
        assert!(issuers("iso4217/XAU").is_empty());
        let id = CurrencyId::parse("iso4217/HKD").expect("an identity");
        assert_eq!(
            bundled().issuers_of(&id).count(),
            issuers("iso4217/HKD").len()
        );
    }
}
