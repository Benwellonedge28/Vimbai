//! How much is on record about the money that is in use.

use vimbai_common::temporal::CivilDate;

use crate::definition::CurrencyDefinition;
use crate::registry::CurrencyRegistry;

/// The official currencies in use on a day, and the codes of those for which something is missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coverage {
    pub in_use: usize,
    pub without_place: Vec<String>,
    pub without_issuer: Vec<String>,
    pub without_sign: Vec<String>,
    pub without_notes_and_coins: Vec<String>,
}

impl CurrencyRegistry {
    pub fn coverage(&self, day: CivilDate) -> Coverage {
        let used: Vec<&CurrencyDefinition> = self
            .definitions()
            .iter()
            .filter(|one| one.class.is_ordinary_money() && one.period.includes(day))
            .collect();
        let without = |held: &dyn Fn(&CurrencyDefinition) -> bool| -> Vec<String> {
            let missing = used.iter().filter(|one| !held(one));
            missing.map(|one| one.code.to_string()).collect()
        };
        Coverage {
            in_use: used.len(),
            without_place: without(&|one| !self.places_of(one.currency(), day).is_empty()),
            without_issuer: without(&|one| self.issuers_of(one.currency()).next().is_some()),
            without_sign: without(&|one| self.symbol_of(one.currency()).is_some()),
            without_notes_and_coins: without(&|one| {
                !self.accepted_on(one.currency(), day).is_empty()
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn what_is_missing_is_named() {
        let day = CivilDate::new(2026, 12, 27).expect("a day");
        let found = bundled().coverage(day);
        assert!(found.in_use > 140, "{}", found.in_use);
        let has = |list: &[String], code: &str| list.iter().any(|one| one == code);
        assert!(has(&found.without_sign, "KWD") && !has(&found.without_sign, "USD"));
        assert!(!has(&found.without_notes_and_coins, "ZWG"));
        // money that ended is not missed
        assert!(!has(&found.without_notes_and_coins, "BGN"));
        assert!(found.without_place.is_empty(), "{:?}", found.without_place);
    }
}
