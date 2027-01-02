//! Aggregation: only amounts that share scope, basis and unit are added, and a record that appears under several
//! dimensions is counted once.

use std::collections::BTreeSet;

use vimbai_common::Money;

pub struct Item {
    pub record: String,
    pub scope: String,
    pub basis: String,
    pub unit: String,
    pub amount: Money,
}

pub fn aggregate(items: &[Item]) -> Result<Money, String> {
    let Some(first) = items.first() else {
        return Ok(Money::zero());
    };
    let mut seen = BTreeSet::new();
    let mut total = Money::zero();
    for item in items {
        if (item.scope.as_str(), item.basis.as_str(), item.unit.as_str())
            != (
                first.scope.as_str(),
                first.basis.as_str(),
                first.unit.as_str(),
            )
        {
            return Err(format!("{} differs in scope, basis or unit.", item.record));
        }
        if seen.insert(item.record.clone()) {
            total = total.plus(&item.amount);
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(record: &str, unit: &str) -> Item {
        Item {
            record: record.into(),
            scope: "book-b".into(),
            basis: "accrual".into(),
            unit: unit.into(),
            amount: Money::parse("10").unwrap(),
        }
    }

    #[test]
    fn a_record_under_two_dimensions_counts_once() {
        assert_eq!(
            aggregate(&[item("r1", "USD"), item("r1", "USD"), item("r2", "USD")]).unwrap(),
            Money::parse("20").unwrap()
        );
        assert!(aggregate(&[item("r1", "USD"), item("r2", "EUR")]).is_err());
    }
}
