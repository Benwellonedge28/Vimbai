//! Revenue or a cost is recognised when the evidenced fact its rule names has happened, such as goods delivered, and on that fact's day.
//! A status word such as "complete" is not that fact.

use std::collections::BTreeMap;

use vimbai_common::temporal::CivilDate;

use crate::foundation::errors::LedgerError;
use crate::temporal::effective_date::EffectiveDate;

/// The day to recognise on, read from the fact the rule names.
pub fn recognise_on(
    rule_fact: &str,
    facts: &BTreeMap<String, String>,
) -> Result<CivilDate, LedgerError> {
    let said = facts
        .get(rule_fact)
        .ok_or_else(|| LedgerError::UnknownOriginal {
            entry: rule_fact.to_owned(),
        })?;
    EffectiveDate::read(said).map(|day| day.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognition_waits_for_the_named_fact_and_ignores_a_status_word() {
        let mut facts = BTreeMap::from([("status".to_owned(), "complete".to_owned())]);
        assert!(recognise_on("delivered_on", &facts).is_err());
        facts.insert("delivered_on".into(), "2027-01-05".into());
        assert_eq!(
            recognise_on("delivered_on", &facts).unwrap(),
            CivilDate::new(2027, 1, 5).unwrap()
        );
    }
}
