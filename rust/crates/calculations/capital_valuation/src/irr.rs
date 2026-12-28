//! The rate at which flows are worth exactly what they cost.
//!
//! Flows that change direction once, money out and then money in, have one such rate and no other. It is found by halving, in
//! decimals, until its ten places are certain. Flows that change direction more often can have several, and no one of them is the
//! return, so none is given.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{read, text, text_or_null};
use vimbai_common::Money;

use crate::time_value::MOST_PERIODS;

/// The places a rate is certain to.
const PLACES: i64 = 10;
/// The digits the search works with.
const DIGITS: u64 = 60;
/// How often a side is doubled or halved. A rate above a million, or one that loses all but a millionth, is not looked for.
const FARTHEST: usize = 20;

/// What the flows are worth today, less what they cost, when 1 grows to `growth` in a period.
fn net(cost: &Money, flows: &[Money], growth: &Money) -> Money {
    let back = Money::from_i64(1).over(growth);
    flows
        .iter()
        .rev()
        .fold(Money::zero(), |later, flow| {
            later.plus(flow).times(&back).at_most_digits(DIGITS)
        })
        .minus(cost)
}

/// The rate for each period. The cost is paid now, and the first flow comes one period from now.
pub fn rate_of(cost: &Money, flows: &[Money]) -> Result<Money, String> {
    if flows.len() > MOST_PERIODS as usize {
        return Err(format!("at most {MOST_PERIODS} periods can be counted"));
    }
    let now = cost.negate();
    let directions: Vec<bool> = std::iter::once(&now)
        .chain(flows)
        .filter(|flow| !flow.is_zero())
        .map(Money::is_negative)
        .collect();
    match directions
        .windows(2)
        .filter(|pair| pair[0] != pair[1])
        .count()
    {
        0 => return Err("the money only goes one way, so there is no rate".to_string()),
        1 => {}
        _ => {
            return Err(
                "the money changes direction more than once, so there can be more than one rate"
                    .to_string(),
            )
        }
    }
    // paid first: at a low rate the flows are worth more than they cost, at a high one less. Received first, the other way round
    let paid_first = directions[0];
    let too_low = |growth: &Money| {
        let net = net(cost, flows, growth);
        !net.is_zero() && net.is_negative() != paid_first
    };
    let two = Money::from_i64(2);
    let (mut low, mut high) = (Money::from_i64(1), Money::from_i64(1));
    let mut steps = 0..FARTHEST;
    while too_low(&high) {
        steps.next().ok_or("the rate is too high to be found")?;
        low = high.clone();
        high = high.times(&two);
    }
    while !too_low(&low) {
        steps
            .next()
            .ok_or("the rate is too close to losing everything to be found")?;
        high = low.clone();
        low = low.over(&two);
    }
    let certain = Money::from_i64(1).over(&Money::from_i64(10).pow(PLACES as u32 + 2));
    while high.minus(&low) > certain {
        let middle = low.plus(&high).over(&two);
        if too_low(&middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    Ok(high.round(PLACES).minus(&Money::from_i64(1)))
}

/// A rate as a percentage, or null with the reason.
pub(crate) fn as_percentage(found: &Result<Money, String>) -> (Value, Value) {
    let percentage = found
        .as_ref()
        .ok()
        .map(|rate| rate.times(&Money::from_i64(100)));
    (
        text_or_null(percentage.as_ref(), 2),
        json!(found.as_ref().err()),
    )
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    initial_investment: Money,
    cash_flows: Vec<Money>,
}

/// The rate as a percentage with four places, and what the flows are worth at it, which is nothing or next to nothing.
pub fn quick_irr_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    if request.cash_flows.is_empty() {
        return Err("cash_flows is required".into());
    }
    let (cost, flows) = (&request.initial_investment, &request.cash_flows);
    let rate = rate_of(cost, flows)?;
    let left = net(cost, flows, &rate.plus(&Money::from_i64(1)));
    Ok(json!({
        "irr": text(&rate.times(&Money::from_i64(100)), 4),
        "npv_at_irr": text(&left, 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(cost: &str, flows: &[&str]) -> Result<String, String> {
        let flows: Vec<Money> = flows
            .iter()
            .map(|flow| Money::parse(flow).unwrap())
            .collect();
        rate_of(&Money::parse(cost).unwrap(), &flows).map(|rate| rate.to_every_place())
    }

    #[test]
    fn a_rate_that_ends_is_found_exactly() {
        assert_eq!(found("100", &["110"]).unwrap(), "0.10");
        assert_eq!(found("100", &["0", "121"]).unwrap(), "0.10");
        assert_eq!(found("100", &["100"]).unwrap(), "0.00");
        assert_eq!(found("100", &["50"]).unwrap(), "-0.50");
        assert_eq!(found("1", &["1000"]).unwrap(), "999.00");
        assert_eq!(
            found("1000000000000000000000.01", &["1100000000000000000000.011"]).unwrap(),
            "0.10"
        );
    }

    #[test]
    fn a_rate_that_does_not_end_is_right_to_ten_places() {
        // 1000 = 600 / g + 600 / g², so g is 3 and the root of 69 over 10
        assert_eq!(found("1000", &["600", "600"]).unwrap(), "0.1306623863");
    }

    #[test]
    fn money_received_first_has_a_rate_as_well() {
        assert_eq!(found("-100", &["-110"]).unwrap(), "0.10");
    }

    #[test]
    fn flows_that_turn_twice_have_no_single_rate() {
        // both a tenth and a fifth fit here
        assert!(found("100", &["230", "-132"])
            .unwrap_err()
            .contains("more than one"));
        assert!(found("100", &["-10", "-10"])
            .unwrap_err()
            .contains("one way"));
        assert!(found("0", &[]).is_err());
        assert!(found("1", &["10000000"]).unwrap_err().contains("too high"));
        assert!(found("10000000", &["1"]).unwrap_err().contains("too close"));
    }

    #[test]
    fn the_quick_answer() {
        let out =
            quick_irr_from_json(&json!({ "initial_investment": 1000, "cash_flows": [600, 600] }))
                .unwrap();
        assert_eq!(out, json!({ "irr": "13.0662", "npv_at_irr": "0.00" }));
        assert!(
            quick_irr_from_json(&json!({ "initial_investment": 1000, "cash_flows": [] })).is_err()
        );
    }
}
