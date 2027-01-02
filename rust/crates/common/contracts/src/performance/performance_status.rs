//! Units ordered, delivered and accepted, and the amount the accepted units come to.

use vimbai_common::Money;

use crate::ContractError;

/// Quantities are exact; a unit price is in the contract's currency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Performance {
    pub ordered: Money,
    pub delivered: Money,
    pub accepted: Money,
    pub unit_price: Money,
    pub places: i64,
}

/// What the accepted units come to is an amount that may be proposed. It is not a payment, not a settlement and not revenue: a draft
/// invoice or a payment notice proves none of those, and Accounting decides what to recognise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PerformanceAssessment {
    pub not_delivered: Money,
    pub awaiting_acceptance: Money,
    pub accepted: Money,
    pub proposed_amount: Money,
}

pub fn assess(performance: &Performance) -> Result<PerformanceAssessment, ContractError> {
    let negative = [
        &performance.ordered,
        &performance.delivered,
        &performance.accepted,
        &performance.unit_price,
    ]
    .iter()
    .any(|one| one.is_negative());
    if negative {
        return Err(ContractError::Definition(
            "quantities and prices are not below nothing".to_owned(),
        ));
    }
    if performance.delivered > performance.ordered || performance.accepted > performance.delivered {
        return Err(ContractError::Definition(
            "more cannot be delivered than was ordered, nor accepted than was delivered".to_owned(),
        ));
    }
    let proposed = performance.accepted.times(&performance.unit_price);
    if proposed.round(performance.places) != proposed {
        return Err(ContractError::Definition(format!(
            "the accepted units come to {}, which the currency cannot pay without rounding; the terms must say how",
            proposed.to_every_place()
        )));
    }
    Ok(PerformanceAssessment {
        not_delivered: performance.ordered.minus(&performance.delivered),
        awaiting_acceptance: performance.delivered.minus(&performance.accepted),
        accepted: performance.accepted.clone(),
        proposed_amount: proposed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::money;

    #[test]
    fn ten_ordered_seven_delivered_six_accepted_proposes_fifteen_and_nothing_more() {
        let found = assess(&Performance {
            ordered: money("10"),
            delivered: money("7"),
            accepted: money("6"),
            unit_price: money("2.50"),
            places: 2,
        })
        .expect("assessed");
        assert_eq!(found.proposed_amount.to_fixed(2), "15.00");
        assert_eq!(
            (
                found.not_delivered.to_fixed(0),
                found.awaiting_acceptance.to_fixed(0)
            ),
            ("3".to_owned(), "1".to_owned())
        );
        let more = assess(&Performance {
            accepted: money("8"),
            ..Performance {
                ordered: money("10"),
                delivered: money("7"),
                accepted: money("6"),
                unit_price: money("2.50"),
                places: 2,
            }
        });
        assert!(more.is_err());
    }
}
