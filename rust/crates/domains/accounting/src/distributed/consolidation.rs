//! Consolidation (DISTRIBUTED-CONSOLIDATION): entity snapshots are combined under the group's elimination and
//! currency policies. An entity whose snapshot is missing marks the group result incomplete.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub struct EntityTotal {
    pub entity: String,
    pub currency: String,
    pub amount: Money,
    /// Amounts owed to or by other group entities, to be eliminated.
    pub intragroup: Money,
}

#[derive(Debug, PartialEq, Eq)]
pub struct GroupTotal {
    pub amount: Money,
    pub complete: bool,
    pub missing: Vec<String>,
}

/// Translate each entity at the group's rate and eliminate intragroup amounts. A currency without a rate is refused.
pub fn consolidate(
    entities: &[&str],
    totals: &[EntityTotal],
    group_currency: &str,
    rates: &BTreeMap<String, Money>,
) -> Result<GroupTotal, String> {
    let mut amount = Money::zero();
    for total in totals
        .iter()
        .filter(|total| entities.contains(&total.entity.as_str()))
    {
        let net = total.amount.minus(&total.intragroup);
        let translated = if total.currency == group_currency {
            net
        } else {
            let rate = rates
                .get(&total.currency)
                .ok_or_else(|| format!("No rate from {} to {group_currency}.", total.currency))?;
            net.times(rate)
        };
        amount = amount.plus(&translated);
    }
    let missing: Vec<String> = entities
        .iter()
        .filter(|entity| !totals.iter().any(|total| total.entity == **entity))
        .map(|entity| (*entity).to_owned())
        .collect();
    Ok(GroupTotal {
        amount,
        complete: missing.is_empty(),
        missing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(entity: &str, currency: &str, amount: &str, intragroup: &str) -> EntityTotal {
        EntityTotal {
            entity: entity.into(),
            currency: currency.into(),
            amount: Money::parse(amount).unwrap(),
            intragroup: Money::parse(intragroup).unwrap(),
        }
    }

    #[test]
    fn eliminates_translates_and_marks_missing_entities() {
        let rates = BTreeMap::from([("EUR".to_string(), Money::parse("1.1").unwrap())]);
        let group = consolidate(
            &["a", "b", "c"],
            &[total("a", "USD", "100", "20"), total("b", "EUR", "50", "0")],
            "USD",
            &rates,
        )
        .unwrap();
        assert_eq!(group.amount, Money::parse("135").unwrap());
        assert!(!group.complete);
        assert_eq!(group.missing, vec!["c".to_string()]);
        assert!(consolidate(&["b"], &[total("b", "ZAR", "1", "0")], "USD", &rates).is_err());
    }
}
