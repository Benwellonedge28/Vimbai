//! What is owed on leases, when it is repaid, and what one payment does to it.
//!
//! The rate is for a year, and each payment falls at the end of its month, quarter, half year or year.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{not_below_zero, read, text, text_or_null};
use vimbai_common::Money;

/// How many payments there are in a year.
pub(crate) fn payments_per_year(frequency: &str) -> Result<usize, String> {
    match frequency {
        "monthly" => Ok(12),
        "quarterly" => Ok(4),
        "semiannual" => Ok(2),
        "annual" => Ok(1),
        other => Err(format!(
            "payment_frequency {other:?}: use monthly, quarterly, semiannual or annual"
        )),
    }
}

/// The part of the yearly rate that falls between two payments.
pub(crate) fn rate_between(discount_rate: &Money, per_year: usize) -> Money {
    discount_rate.over(&Money::from_i64(per_year as i64))
}

/// What is owed before the first payment and after each one. The last is always zero.
pub(crate) fn balances(payments: &[Money], rate: &Money) -> Vec<Money> {
    let growth = Money::from_i64(1).plus(rate);
    let mut owed = vec![Money::zero()];
    for payment in payments.iter().rev() {
        let after = &owed[owed.len() - 1];
        owed.push(after.plus(payment).over(&growth));
    }
    owed.reverse();
    owed
}

fn yearly() -> String {
    "annual".to_string()
}

#[derive(Debug, Clone, Deserialize)]
struct Lease {
    lease_id: String,
    #[serde(default)]
    lease_term_months: Option<usize>,
    payments: Vec<Money>,
    #[serde(default = "yearly")]
    payment_frequency: String,
    discount_rate: Money,
    /// What it cost to get the lease, and what was paid before it started. Both belong to the asset.
    #[serde(default)]
    initial_direct_costs: Money,
    #[serde(default)]
    prepaid_payments: Money,
    /// What the owner of the asset gave to get the lease signed.
    #[serde(default)]
    lease_incentives: Money,
}

struct Measured {
    asset: Money,
    /// What is owed at the start and at the end of each year, to the cent.
    year_ends: Vec<Money>,
    paid: Vec<Money>,
}

fn measure(lease: &Lease) -> Result<Measured, String> {
    let named = |problem: String| format!("lease {}: {problem}", lease.lease_id);
    let per_year = payments_per_year(&lease.payment_frequency).map_err(named)?;
    not_below_zero(&lease.discount_rate, "discount_rate").map_err(named)?;
    for payment in &lease.payments {
        not_below_zero(payment, "a payment").map_err(named)?;
    }
    if let Some(months) = lease.lease_term_months {
        let expected = months * per_year / 12;
        if months * per_year % 12 == 0 && expected != lease.payments.len() {
            return Err(named(format!(
                "{months} months are {expected} payments, and {} were sent",
                lease.payments.len()
            )));
        }
    }
    let owed = balances(
        &lease.payments,
        &rate_between(&lease.discount_rate, per_year),
    );
    let years = lease.payments.chunks(per_year);
    let year_ends: Vec<Money> = (0..=years.len())
        .map(|year| owed[(year * per_year).min(owed.len() - 1)].round(2))
        .collect();
    Ok(Measured {
        asset: year_ends[0]
            .plus(&lease.initial_direct_costs)
            .plus(&lease.prepaid_payments)
            .minus(&lease.lease_incentives),
        paid: years.map(|year| Money::sum(year.iter())).collect(),
        year_ends,
    })
}

/// The liability and the asset of each lease, and what each year from its start repays.
pub fn measure_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        #[serde(default)]
        company_id: Option<String>,
        leases: Vec<Lease>,
    }
    let request: Request = read(payload)?;
    let measured: Vec<Measured> = request
        .leases
        .iter()
        .map(measure)
        .collect::<Result<_, _>>()?;
    let longest = measured.iter().map(|lease| lease.paid.len()).max();
    let schedule: Vec<Value> = (0..longest.unwrap_or(0))
        .map(|year| {
            let running = || measured.iter().filter(|lease| year < lease.paid.len());
            let repaid: Vec<Money> = running()
                .map(|lease| lease.year_ends[year].minus(&lease.year_ends[year + 1]))
                .collect();
            let repaid = Money::sum(repaid.iter());
            let paid = Money::sum(running().map(|lease| &lease.paid[year]));
            json!({
                "year": year + 1,
                "amount": text(&repaid, 2),
                "payments": text(&paid, 2),
                "interest": text(&paid.minus(&repaid), 2),
            })
        })
        .collect();
    let details: Vec<Value> = request
        .leases
        .iter()
        .zip(&measured)
        .map(|(lease, measured)| {
            json!({
                "lease_id": lease.lease_id,
                "liability": text(&measured.year_ends[0], 2),
                "asset": text(&measured.asset, 2),
            })
        })
        .collect();
    let liability = Money::sum(measured.iter().map(|lease| &lease.year_ends[0]));
    let asset = Money::sum(measured.iter().map(|lease| &lease.asset));
    Ok(json!({
        "company_id": request.company_id,
        "total_lease_liability": text(&liability, 2),
        "total_right_of_use_asset": text(&asset, 2),
        "lease_details": details,
        "maturity_schedule": schedule,
    }))
}

/// What a payment pays of the interest since the last one, and of the debt itself.
///
/// It needs what was owed before it. Until 2026-12-26 every payment was 30% interest, and every lease had 100000 left.
pub fn payment_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        #[serde(default)]
        lease_id: Option<String>,
        payment_amount: Money,
        #[serde(default)]
        lease_liability: Option<Money>,
        #[serde(default)]
        discount_rate: Option<Money>,
        #[serde(default)]
        payment_frequency: Option<String>,
    }
    let request: Request = read(payload)?;
    not_below_zero(&request.payment_amount, "payment_amount")?;
    let mut missing = Vec::new();
    for (name, absent) in [
        ("lease_liability", request.lease_liability.is_none()),
        ("discount_rate", request.discount_rate.is_none()),
        ("payment_frequency", request.payment_frequency.is_none()),
    ] {
        if absent {
            missing.push(name);
        }
    }
    let split = match (
        &request.lease_liability,
        &request.discount_rate,
        &request.payment_frequency,
    ) {
        (Some(owed), Some(rate), Some(frequency)) => {
            not_below_zero(owed, "lease_liability")?;
            not_below_zero(rate, "discount_rate")?;
            let rate = rate_between(rate, payments_per_year(frequency)?);
            let interest = owed.times(&rate).round(2);
            let principal = request.payment_amount.minus(&interest);
            let left = owed.minus(&principal);
            if left.is_negative() {
                return Err(format!(
                    "payment_amount is more than the {} that is owed with the interest",
                    owed.plus(&interest).to_fixed(2)
                ));
            }
            Some((principal, interest, left))
        }
        _ => None,
    };
    let (principal, interest, left) = match &split {
        Some((principal, interest, left)) => (Some(principal), Some(interest), Some(left)),
        None => (None, None, None),
    };
    Ok(json!({
        "lease_id": request.lease_id,
        "principal_paid": text_or_null(principal, 2),
        "interest_paid": text_or_null(interest, 2),
        "remaining_balance": text_or_null(left, 2),
        "liability_reduction": text_or_null(principal, 2),
        "missing_figures": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_payment_pays_the_interest_first() {
        let asked = json!({"lease_id": "L1", "payment_amount": "1000", "lease_liability": "20000",
                           "discount_rate": "0.12", "payment_frequency": "monthly"});
        let out = payment_from_json(&asked).unwrap();
        assert_eq!(out["interest_paid"], "200.00"); // one hundredth a month
        assert_eq!(out["principal_paid"], "800.00");
        assert_eq!(out["liability_reduction"], "800.00");
        assert_eq!(out["remaining_balance"], "19200.00");
    }

    #[test]
    fn a_payment_below_the_interest_adds_to_the_debt() {
        let asked = json!({"payment_amount": "100", "lease_liability": "20000",
                           "discount_rate": "0.12", "payment_frequency": "monthly"});
        let out = payment_from_json(&asked).unwrap();
        assert_eq!(out["principal_paid"], "-100.00");
        assert_eq!(out["remaining_balance"], "20100.00");
    }

    #[test]
    fn without_what_is_owed_a_payment_is_not_split() {
        let out = payment_from_json(&json!({"lease_id": "L1", "payment_amount": 1000})).unwrap();
        assert_eq!(out["interest_paid"], Value::Null);
        assert_eq!(out["remaining_balance"], Value::Null);
        let missing = json!(["lease_liability", "discount_rate", "payment_frequency"]);
        assert_eq!(out["missing_figures"], missing);
    }

    #[test]
    fn more_than_is_owed_is_refused() {
        let asked = json!({"payment_amount": "101.01", "lease_liability": "100",
                           "discount_rate": "0.01", "payment_frequency": "annual"});
        let error = payment_from_json(&asked).unwrap_err();
        assert!(error.contains("101.00"), "{error}");
    }

    fn one(lease: Value) -> Result<Value, String> {
        measure_from_json(&json!({"company_id": "c-1", "leases": [lease]}))
    }

    #[test]
    fn each_year_repays_its_own_part() {
        let out =
            one(json!({"lease_id": "L1", "payments": ["110", "121"], "discount_rate": "0.1"}))
                .unwrap();
        assert_eq!(out["total_lease_liability"], "200.00");
        let schedule = &out["maturity_schedule"];
        assert_eq!(schedule[0]["interest"], "20.00");
        assert_eq!(schedule[0]["amount"], "90.00");
        assert_eq!(schedule[1]["amount"], "110.00");
        assert_eq!(schedule[1]["payments"], "121.00");
        assert_eq!(schedule.as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_monthly_payment_is_discounted_by_the_month() {
        let payments = vec!["1000"; 12];
        let asked = json!({"lease_id": "L1", "payments": payments, "payment_frequency": "monthly",
                           "discount_rate": "0.12", "lease_term_months": 12});
        let out = one(asked).unwrap();
        assert_eq!(out["total_lease_liability"], "11255.08");
        assert_eq!(out["maturity_schedule"][0]["amount"], "11255.08");
        assert_eq!(out["maturity_schedule"][0]["interest"], "744.92");
    }

    #[test]
    fn the_asset_has_the_costs_and_not_the_incentives() {
        let asked = json!({"lease_id": "L1", "payments": ["110"], "discount_rate": "0.1",
                           "initial_direct_costs": "20", "prepaid_payments": "7",
                           "lease_incentives": "5"});
        let out = one(asked).unwrap();
        assert_eq!(out["total_lease_liability"], "100.00");
        assert_eq!(out["total_right_of_use_asset"], "122.00");
    }

    #[test]
    fn a_lease_that_cannot_be_right_is_refused_by_name() {
        let asked = json!({"lease_id": "L7", "payments": ["x"], "discount_rate": "0.1"});
        assert!(one(asked).is_err());
        let asked = json!({"lease_id": "L7", "payments": ["1"], "discount_rate": "0.1",
                           "lease_term_months": 24});
        let error = one(asked).unwrap_err();
        assert_eq!(error, "lease L7: 24 months are 2 payments, and 1 were sent");
        let asked = json!({"lease_id": "L7", "payments": ["1"], "discount_rate": "0.1",
                           "payment_frequency": "daily"});
        assert!(one(asked).unwrap_err().contains("daily"));
    }

    #[test]
    fn a_large_lease_keeps_every_digit_and_an_empty_one_owes_nothing() {
        let asked = json!({"lease_id": "L1", "payments": ["123456789012345678901.55"],
                           "discount_rate": "0"});
        let out = one(asked).unwrap();
        assert_eq!(out["total_lease_liability"], "123456789012345678901.55");
        let out = one(json!({"lease_id": "L1", "payments": [], "discount_rate": "0.1"})).unwrap();
        assert_eq!(out["total_lease_liability"], "0.00");
        assert_eq!(out["maturity_schedule"], json!([]));
    }
}
