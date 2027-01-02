//! Present value: an ordered schedule of cash flows, a timing convention and an authorised rate, all pinned. Cash flows
//! in different currencies, or on a different time base from the rate, are refused.

use vimbai_common::Money;

pub struct Flow {
    pub period: u32,
    pub amount: Money,
    pub currency: String,
}

/// Discount end-of-period flows at a per-period rate.
pub fn present_value(
    flows: &[Flow],
    rate_per_period: &Money,
    rate_basis: &str,
    flow_basis: &str,
) -> Result<Money, String> {
    if rate_basis != flow_basis {
        return Err(format!(
            "The rate is per {rate_basis} and the flows are per {flow_basis}."
        ));
    }
    if flows
        .windows(2)
        .any(|pair| pair[0].currency != pair[1].currency)
    {
        return Err("The schedule mixes currencies.".into());
    }
    if flows.windows(2).any(|pair| pair[0].period > pair[1].period) {
        return Err("The schedule is not in order.".into());
    }
    let factor = Money::from_i64(1).plus(rate_per_period);
    let mut total = Money::zero();
    for flow in flows {
        total = total.plus(&flow.amount.over(&factor.pow(flow.period)));
    }
    Ok(total.round_half_up(6))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow(period: u32, amount: &str, currency: &str) -> Flow {
        Flow {
            period,
            amount: Money::parse(amount).unwrap(),
            currency: currency.into(),
        }
    }

    #[test]
    fn discounting_and_its_refusals() {
        let pv = present_value(
            &[flow(1, "110", "USD")],
            &Money::parse("0.1").unwrap(),
            "year",
            "year",
        )
        .unwrap();
        assert_eq!(pv, Money::parse("100").unwrap());
        assert!(present_value(
            &[flow(1, "1", "USD"), flow(2, "1", "EUR")],
            &Money::parse("0.1").unwrap(),
            "year",
            "year"
        )
        .is_err());
        assert!(present_value(
            &[flow(1, "1", "USD")],
            &Money::parse("0.1").unwrap(),
            "year",
            "month"
        )
        .is_err());
    }
}
