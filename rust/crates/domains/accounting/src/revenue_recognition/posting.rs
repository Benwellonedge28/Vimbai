//! Posting revenue: the recognition event, the obligation's edition (which only moves forward) and the durable receipt are
//! bound together. After a timeout the original operation is recovered before anything is applied again, so a USD 700
//! completion on a USD 1,200 obligation with USD 500 already recognised posts exactly USD 700 once.

use std::collections::BTreeMap;

use vimbai_common::Money;

use super::performance_obligation::Obligation;

#[derive(Debug, PartialEq, Eq)]
pub enum Posted {
    New { operation: String, amount: Money },
    Recovered { operation: String, receipt: String },
}

pub fn post(
    obligation: &mut Obligation,
    operation: &str,
    earned_total: &Money,
    receipts: &BTreeMap<String, String>,
) -> Result<Posted, String> {
    if let Some(receipt) = receipts.get(operation) {
        if obligation.recognised_to_date != *earned_total {
            obligation.recognised_to_date = earned_total.clone();
            obligation.edition += 1;
        }
        return Ok(Posted::Recovered {
            operation: operation.into(),
            receipt: receipt.clone(),
        });
    }
    let delta = earned_total.minus(&obligation.recognised_to_date);
    if delta.is_negative() || delta.is_zero() {
        return Err("There is nothing new to recognise.".into());
    }
    Ok(Posted::New {
        operation: operation.into(),
        amount: delta,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interrupted_update_is_repaired_without_a_second_journal() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut obligation = Obligation {
            id: "po-1".into(),
            price: money("1200"),
            recognised_to_date: money("500"),
            edition: 1,
        };
        assert_eq!(
            post(&mut obligation, "op-7", &money("1200"), &BTreeMap::new()).unwrap(),
            Posted::New {
                operation: "op-7".into(),
                amount: money("700")
            }
        );
        let receipts = BTreeMap::from([("op-7".to_string(), "J-700".to_string())]);
        assert!(matches!(
            post(&mut obligation, "op-7", &money("1200"), &receipts).unwrap(),
            Posted::Recovered { .. }
        ));
        assert_eq!(
            (obligation.recognised_to_date.clone(), obligation.edition),
            (money("1200"), 2)
        );
        assert!(matches!(
            post(&mut obligation, "op-7", &money("1200"), &receipts).unwrap(),
            Posted::Recovered { .. }
        ));
        assert_eq!(obligation.edition, 2);
    }
}
