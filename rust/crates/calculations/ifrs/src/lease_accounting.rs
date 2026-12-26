//! IFRS 16 in full: what is owed, the asset, the cost of the year, extensions, changing payments, and selling an asset to
//! rent it back.
//!
//! As in [`crate::lease_management`], the rate is for a year and each payment falls at the end of its time.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    above_zero, as_sent, not_below_zero, ratio, read, text, text_or_null,
};
use vimbai_common::Money;

use crate::lease_management::{balances, payments_per_year, rate_between};

/// No lease is longer.
const MOST_YEARS: i64 = 1000;

fn yes() -> bool {
    true
}

fn monthly() -> String {
    "monthly".to_string()
}

/// Equal payments, and what may have to be paid at the end when the asset is worth less than was promised.
struct Payments {
    per_year: usize,
    owed: Vec<Money>,
    paid: Vec<Money>,
}

impl Payments {
    fn new(
        amounts: Vec<Money>,
        at_the_end: &Money,
        yearly_rate: &Money,
        frequency: &str,
    ) -> Result<Self, String> {
        not_below_zero(yearly_rate, "discount_rate")?;
        not_below_zero(at_the_end, "guaranteed_residual_value")?;
        let per_year = payments_per_year(frequency)?;
        let mut paid = amounts;
        let last = paid.last_mut().ok_or("a lease needs a payment")?;
        *last = last.plus(at_the_end);
        let rate = rate_between(yearly_rate, per_year);
        let owed = balances(&paid, &rate)
            .iter()
            .map(|one| one.round(2))
            .collect();
        Ok(Self {
            per_year,
            owed,
            paid,
        })
    }

    fn first_owed(&self) -> &Money {
        &self.owed[0]
    }

    fn owed_after_a_year(&self) -> &Money {
        &self.owed[self.per_year.min(self.paid.len())]
    }

    /// Of the first year, and of the whole time.
    fn interest(&self) -> (Money, Money) {
        let first = Money::sum(self.paid.iter().take(self.per_year));
        let repaid = self.first_owed().minus(self.owed_after_a_year());
        let all = Money::sum(self.paid.iter()).minus(self.first_owed());
        (first.minus(&repaid), all)
    }
}

/// How many payments there are in so many years.
fn number_of(years: i64, frequency: &str) -> Result<usize, String> {
    if !(1..=MOST_YEARS).contains(&years) {
        return Err(format!("a lease lasts from 1 to {MOST_YEARS} years"));
    }
    Ok(years as usize * payments_per_year(frequency)?)
}

#[derive(Debug, Clone, Deserialize)]
struct Lease {
    lease_id: String,
    /// `short_term` and `low_value` can stay out of the books; any other is measured.
    #[serde(default)]
    lease_type: String,
    #[serde(default)]
    lease_commencement_date: String,
    lease_term_years: i64,
    #[serde(default = "monthly")]
    payment_frequency: String,
    payment_amount: Money,
    /// Checked against the term when it is sent.
    #[serde(default)]
    number_of_payments: Option<usize>,
    /// Without it, the rate at which the company itself could borrow is used.
    #[serde(default)]
    discount_rate: Option<Money>,
    #[serde(default)]
    initial_direct_costs: Money,
    #[serde(default)]
    lease_incentive_received: Money,
    #[serde(default)]
    prepaid_lease_payments: Money,
    /// Of the year, and not in the liability.
    #[serde(default)]
    variable_lease_payments: Money,
    #[serde(default)]
    renewal_options_probable: bool,
    #[serde(default)]
    renewal_term_years: Option<i64>,
    /// Without it, the payments go on as they are.
    #[serde(default)]
    renewal_payment_amount: Option<Money>,
    /// What is expected to be paid under it.
    #[serde(default)]
    guaranteed_residual_value: Money,
}

impl Lease {
    /// The years and the payments, with those of an extension that is likely.
    fn payments(&self, borrowing: Option<&Money>) -> Result<(i64, Money, Payments), String> {
        let rate = self.discount_rate.as_ref().or(borrowing);
        let rate = rate.ok_or("discount_rate or incremental_borrowing_rate is needed")?;
        let mut years = self.lease_term_years;
        let mut amounts = vec![self.payment_amount.clone(); self.count()?];
        if self.renewal_options_probable {
            let more = self
                .renewal_term_years
                .ok_or("renewal_term_years is needed when the extension is likely")?;
            let amount = self.renewal_payment_amount.as_ref();
            let amount = amount.unwrap_or(&self.payment_amount);
            not_below_zero(amount, "renewal_payment_amount")?;
            let further = number_of(more, &self.payment_frequency)?;
            amounts.extend(vec![amount.clone(); further]);
            years += more;
        }
        let at_the_end = &self.guaranteed_residual_value;
        let payments = Payments::new(amounts, at_the_end, rate, &self.payment_frequency)?;
        Ok((years, rate.clone(), payments))
    }

    fn count(&self) -> Result<usize, String> {
        not_below_zero(&self.payment_amount, "payment_amount")?;
        let count = number_of(self.lease_term_years, &self.payment_frequency)?;
        match self.number_of_payments {
            Some(sent) if sent != count => Err(format!(
                "{} years are {count} payments, and {sent} were sent",
                self.lease_term_years
            )),
            _ => Ok(count),
        }
    }
}

/// Every lease at its start, with the cost of its first year.
///
/// Until 2026-12-26 a lease left out of the books always cost twelve payments, an extension was always two years and its
/// payments were not owed, and the interest was 30% now and 70% later.
pub fn measure_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        #[serde(default)]
        company_id: String,
        #[serde(default)]
        reporting_date: String,
        leases: Vec<Lease>,
        #[serde(default)]
        incremental_borrowing_rate: Option<Money>,
        #[serde(default = "yes")]
        include_short_term_exemption: bool,
        #[serde(default = "yes")]
        include_low_value_exemption: bool,
    }
    let request: Request = read(payload)?;
    let (mut liabilities, mut assets, mut costs) = (Vec::new(), Vec::new(), Vec::new());
    let zero = Money::zero;
    let (mut owed, mut owed_soon, mut worth) = (zero(), zero(), zero());
    let (mut interest_now, mut interest_all) = (zero(), zero());
    for lease in &request.leases {
        let named = |problem: String| format!("lease {}: {problem}", lease.lease_id);
        let variable = &lease.variable_lease_payments;
        let short = lease.lease_type == "short_term" && request.include_short_term_exemption;
        let low = lease.lease_type == "low_value" && request.include_low_value_exemption;
        if short && lease.lease_term_years > 1 {
            return Err(named("a short_term lease is not longer than a year".into()));
        }
        if short || low {
            let count = lease.count().map_err(named)?;
            let per_year = payments_per_year(&lease.payment_frequency).map_err(named)?;
            let in_year = Money::from_i64(count.min(per_year) as i64);
            let cost = lease.payment_amount.times(&in_year);
            let when = |is: bool| text(&if is { cost.clone() } else { zero() }, 2);
            costs.push(json!({
                "lease_id": lease.lease_id,
                "interest_expense": "0.00",
                "depreciation_charge": "0.00",
                "variable_lease_payment": text(variable, 2),
                "short_term_lease_expense": when(short),
                "low_value_lease_expense": when(!short),
                "total_lease_expense": text(&cost.plus(variable), 2),
            }));
            continue;
        }
        let borrowing = request.incremental_borrowing_rate.as_ref();
        let (years, rate, payments) = lease.payments(borrowing).map_err(named)?;
        let liability = payments.first_owed();
        let soon = liability.minus(payments.owed_after_a_year());
        let (interest, all) = payments.interest();
        let asset = liability
            .plus(&lease.initial_direct_costs)
            .plus(&lease.prepaid_lease_payments)
            .minus(&lease.lease_incentive_received);
        let depreciation = asset.over(&Money::from_i64(years)).round(2);
        liabilities.push(json!({
            "lease_id": lease.lease_id,
            "lease_commencement_date": lease.lease_commencement_date,
            "lease_term_years": years,
            "payment_amount": as_sent(&lease.payment_amount),
            "number_of_payments": payments.paid.len(),
            "discount_rate": rate,
            "guaranteed_residual_value": as_sent(&lease.guaranteed_residual_value),
            "initial_measurement": text(liability, 2),
            "due_within_a_year": text(&soon, 2),
            "due_later": text(payments.owed_after_a_year(), 2),
        }));
        assets.push(json!({
            "lease_id": lease.lease_id,
            "initial_lease_liability": text(liability, 2),
            "initial_direct_costs": text(&lease.initial_direct_costs, 2),
            "lease_incentive_received": text(&lease.lease_incentive_received, 2),
            "prepaid_lease_payments": text(&lease.prepaid_lease_payments, 2),
            "initial_recognition": text(&asset, 2),
            "depreciation_period": years,
            "annual_depreciation": text(&depreciation, 2),
        }));
        let cost = interest.plus(&depreciation).plus(variable);
        costs.push(json!({
            "lease_id": lease.lease_id,
            "interest_expense": text(&interest, 2),
            "depreciation_charge": text(&depreciation, 2),
            "variable_lease_payment": text(variable, 2),
            "short_term_lease_expense": "0.00",
            "low_value_lease_expense": "0.00",
            "total_lease_expense": text(&cost, 2),
        }));
        owed = owed.plus(liability);
        owed_soon = owed_soon.plus(&soon);
        worth = worth.plus(&asset);
        interest_now = interest_now.plus(&interest);
        interest_all = interest_all.plus(&all);
    }
    Ok(json!({
        "company_id": request.company_id,
        "reporting_date": request.reporting_date,
        "total_lease_liability": text(&owed, 2),
        "lease_liability_current": text(&owed_soon, 2),
        "lease_liability_non_current": text(&owed.minus(&owed_soon), 2),
        "total_rou_assets": text(&worth, 2),
        "lease_liabilities": liabilities,
        "rou_assets": assets,
        "lease_expenses": costs,
        // still to come: in the first year, and after it
        "interest_payable_current": text(&interest_now, 2),
        "interest_payable_non_current": text(&interest_all.minus(&interest_now), 2),
        "total_interest_expense": text(&interest_now, 2),
    }))
}

/// Every payment of one lease, with its interest. The last one has what is due at the end.
pub fn schedule_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        payment_amount: Money,
        number_of_payments: usize,
        discount_rate: Money,
        #[serde(default = "monthly")]
        payment_frequency: String,
        #[serde(default)]
        guaranteed_residual: Money,
    }
    let request: Request = read(payload)?;
    not_below_zero(&request.payment_amount, "payment_amount")?;
    let most = number_of(MOST_YEARS, &request.payment_frequency)?;
    if request.number_of_payments > most {
        return Err(format!("number_of_payments: {most} is the most"));
    }
    let measured = |at_the_end: &Money| {
        let amounts = vec![request.payment_amount.clone(); request.number_of_payments];
        let frequency = &request.payment_frequency;
        Payments::new(amounts, at_the_end, &request.discount_rate, frequency)
    };
    let without = measured(&Money::zero())?;
    let payments = measured(&request.guaranteed_residual)?;
    let rows: Vec<Value> = payments
        .paid
        .iter()
        .zip(payments.owed.windows(2))
        .enumerate()
        .map(|(index, (paid, owed))| {
            let repaid = owed[0].minus(&owed[1]);
            json!({
                "period": index + 1,
                "payment": text(paid, 2),
                "interest": text(&paid.minus(&repaid), 2),
                "principal": text(&repaid, 2),
                "remaining_balance": text(&owed[1], 2),
            })
        })
        .collect();
    let at_the_end = payments.first_owed().minus(without.first_owed());
    Ok(json!({
        "present_value_lease_payments": text(without.first_owed(), 2),
        "present_value_residual": text(&at_the_end, 2),
        "total_lease_liability": text(payments.first_owed(), 2),
        "amortization_schedule": rows,
        "total_interest": text(&payments.interest().1, 2),
    }))
}

/// Whether a lease is likely to be extended: there is much to lose and the business goes on, or something to lose and the
/// rent is more than a tenth below the market.
pub fn extension_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        renewal_option_years: i64,
        market_rent_annual: Money,
        current_rent_annual: Money,
        /// `significant` or `high`, `moderate`, `low` or `none`.
        economic_incentives: String,
        business_use_intent: String,
    }
    let request: Request = read(payload)?;
    let gap = request
        .market_rent_annual
        .minus(&request.current_rent_annual);
    let below = ratio(&gap, &request.market_rent_annual);
    let tenth = Money::from_i64(1).over(&Money::from_i64(10));
    let likely = match request.economic_incentives.as_str() {
        "significant" | "high" => request.business_use_intent == "continue",
        "moderate" => below.as_ref().is_some_and(|below| *below > tenth),
        "low" | "none" => false,
        other => {
            let words = "use significant, moderate, low or none";
            return Err(format!("economic_incentives {other:?}: {words}"));
        }
    };
    Ok(json!({
        "renewal_option_years": request.renewal_option_years,
        "market_rent_annual": text(&request.market_rent_annual, 2),
        "current_rent_annual": text(&request.current_rent_annual, 2),
        "below_market": text_or_null(below.as_ref(), 4),
        "economic_incentives": request.economic_incentives,
        "business_use_intent": request.business_use_intent,
        "renewal_probable": likely,
        "recommended_lease_term_extension": if likely { request.renewal_option_years } else { 0 },
        "reasoning": if likely {
            "Renewal options included"
        } else {
            "Renewal options excluded from lease term"
        },
    }))
}

/// A payment that changes. One that follows an index is part of what is owed; one that follows the sales or the use is a
/// cost when it comes. Until 2026-12-26 it was said the other way round.
///
/// `variable_rate` is a percentage of the sales, or the growth of the index, where 0.05 is 5%.
pub fn variable_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        lease_id: String,
        /// `percentage_of_sales`, `usage_based` or `index_rate`.
        variable_payment_type: String,
        /// The sales, the price of one use, or the payment before the index changed.
        base_amount: Money,
        #[serde(default)]
        variable_rate: Option<Money>,
        #[serde(default)]
        usage_measure: Option<Money>,
    }
    let request: Request = read(payload)?;
    let rate = || {
        request
            .variable_rate
            .as_ref()
            .ok_or("variable_rate is needed")
    };
    let base = &request.base_amount;
    let expensed = "expensed as incurred";
    let (payment, recognition) = match request.variable_payment_type.as_str() {
        "percentage_of_sales" => (base.times(rate()?).over(&Money::from_i64(100)), expensed),
        "usage_based" => {
            let used = request.usage_measure.as_ref();
            (base.times(used.ok_or("usage_measure is needed")?), expensed)
        }
        "index_rate" => (
            base.times(&Money::from_i64(1).plus(rate()?)),
            "included in lease liability",
        ),
        other => {
            let words = "use percentage_of_sales, usage_based or index_rate";
            return Err(format!("variable_payment_type {other:?}: {words}"));
        }
    };
    Ok(json!({
        "lease_id": request.lease_id,
        "variable_payment_type": request.variable_payment_type,
        "base_amount": as_sent(base),
        "variable_rate": request.variable_rate,
        "usage_measure": request.usage_measure,
        "variable_lease_payment": text(&payment, 2),
        "recognition": recognition,
    }))
}

/// Selling an asset and renting it back.
///
/// When the buyer really gets it (`transfer_is_sale`), the seller keeps the part it rents at the value of the books, and
/// has the gain, or the loss, only on the rest. A price above the value is a loan from the buyer, and one below it is rent paid before.
/// When the buyer does not, the asset stays and the price is a loan.
///
/// Until 2026-12-26 a high rent made it a sale, a gain was earned only at exactly the market price, and then all of it.
pub fn sale_and_leaseback_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        sale_price: Money,
        carrying_amount: Money,
        fair_value: Money,
        lease_payment: Money,
        /// In years.
        lease_term: i64,
        discount_rate: Money,
        #[serde(default = "monthly")]
        payment_frequency: String,
        transfer_is_sale: bool,
    }
    let request: Request = read(payload)?;
    let (price, books, value) = (
        &request.sale_price,
        &request.carrying_amount,
        &request.fair_value,
    );
    above_zero(price, "sale_price")?;
    above_zero(value, "fair_value")?;
    not_below_zero(books, "carrying_amount")?;
    not_below_zero(&request.lease_payment, "lease_payment")?;
    let above = price.minus(value).max_zero();
    let below = value.minus(price).max_zero();
    let count = number_of(request.lease_term, &request.payment_frequency)?;
    let payments = Payments::new(
        vec![request.lease_payment.clone(); count],
        &Money::zero(),
        &request.discount_rate,
        &request.payment_frequency,
    )?;
    let rent = payments.first_owed();
    // what is really paid for using it
    let kept = rent.minus(&above).plus(&below);
    let gain = value.minus(books);
    let (asset, liability, earned, loan) = if request.transfer_is_sale {
        if kept.is_negative() || kept > *value {
            return Err(
                "the rent does not fit the price: it has to be worth no more than the asset"
                    .to_string(),
            );
        }
        let sold = value.minus(&kept);
        let earned = gain.times(&sold).over(value).round(2);
        let asset = kept.times(books).over(value).round(2);
        (asset, rent.minus(&above), earned, above.clone())
    } else {
        (books.clone(), Money::zero(), Money::zero(), price.clone())
    };
    Ok(json!({
        "sale_price": text(price, 2),
        "carrying_amount": text(books, 2),
        "fair_value": text(value, 2),
        "profit_on_sale": text(&price.minus(books), 2),
        "sale_below_fair_value": text(&below, 2),
        "sale_above_fair_value": text(&above, 2),
        "lease_liability": text(&liability, 2),
        "financial_liability": text(&loan, 2),
        "right_of_use_asset_recognized": text(&asset, 2),
        "gain_recognized_immediately": text(&earned, 2),
        "gain_deferred": text(&if request.transfer_is_sale { gain.minus(&earned) } else { gain }, 2),
        "transfer_qualifies_as_sale": request.transfer_is_sale,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lease() -> Value {
        json!({"lease_id": "L1", "lease_term_years": 2, "payment_frequency": "annual",
               "payment_amount": "1100", "discount_rate": "0.1"})
    }

    fn measure(lease: Value) -> Result<Value, String> {
        measure_from_json(&json!({"company_id": "c-1", "leases": [lease]}))
    }

    #[test]
    fn a_lease_is_an_asset_and_a_debt() {
        let mut one = lease();
        one["initial_direct_costs"] = json!("100");
        one["lease_incentive_received"] = json!("9.09");
        one["variable_lease_payments"] = json!("50");
        let out = measure(one).unwrap();
        assert_eq!(out["total_lease_liability"], "1909.09");
        assert_eq!(out["lease_liability_current"], "909.09");
        assert_eq!(out["lease_liability_non_current"], "1000.00");
        assert_eq!(out["total_rou_assets"], "2000.00");
        assert_eq!(out["interest_payable_current"], "190.91");
        assert_eq!(out["interest_payable_non_current"], "100.00");
        let cost = &out["lease_expenses"][0];
        assert_eq!(cost["depreciation_charge"], "1000.00");
        assert_eq!(cost["total_lease_expense"], "1240.91");
    }

    #[test]
    fn a_likely_extension_is_owed_too() {
        let mut one = lease();
        one["renewal_options_probable"] = json!(true);
        assert!(measure(one.clone())
            .unwrap_err()
            .contains("renewal_term_years"));
        one["renewal_term_years"] = json!(1);
        one["renewal_payment_amount"] = json!("1331");
        let out = measure(one).unwrap();
        assert_eq!(out["total_lease_liability"], "2909.09");
        assert_eq!(out["rou_assets"][0]["depreciation_period"], 3);
    }

    #[test]
    fn a_small_or_short_lease_costs_what_is_paid_in_the_year() {
        let mut one = lease();
        one["lease_type"] = json!("low_value");
        one["variable_lease_payments"] = json!("50");
        let out = measure(one.clone()).unwrap();
        assert_eq!(
            out["lease_expenses"][0]["low_value_lease_expense"],
            "1100.00"
        );
        assert_eq!(out["lease_expenses"][0]["total_lease_expense"], "1150.00");
        assert_eq!(out["total_lease_liability"], "0.00");
        let asked = json!({"leases": [one], "include_low_value_exemption": false});
        let out = measure_from_json(&asked).unwrap();
        assert_eq!(out["total_lease_liability"], "1909.09");
        let mut long = lease();
        long["lease_type"] = json!("short_term");
        assert!(measure(long).unwrap_err().contains("longer than a year"));
    }

    #[test]
    fn a_lease_without_a_rate_takes_that_of_the_company() {
        let mut one = lease();
        one["discount_rate"] = Value::Null;
        assert!(measure(one.clone()).is_err());
        let asked = json!({"leases": [one], "incremental_borrowing_rate": "0"});
        let out = measure_from_json(&asked).unwrap();
        assert_eq!(out["total_lease_liability"], "2200.00");
        let mut one = lease();
        one["number_of_payments"] = json!(24);
        let error = measure(one).unwrap_err();
        assert!(error.contains("2 years are 2 payments"), "{error}");
    }

    #[test]
    fn every_payment_is_interest_and_debt() {
        let asked = json!({"payment_amount": "1100", "number_of_payments": 2, "discount_rate": "0.1",
                           "payment_frequency": "annual", "guaranteed_residual": "121"});
        let out = schedule_from_json(&asked).unwrap();
        assert_eq!(out["present_value_lease_payments"], "1909.09");
        assert_eq!(out["present_value_residual"], "100.00");
        assert_eq!(out["total_lease_liability"], "2009.09");
        let rows = &out["amortization_schedule"];
        assert_eq!(rows[0]["interest"], "200.91");
        assert_eq!(rows[0]["remaining_balance"], "1110.00");
        assert_eq!(rows[1]["payment"], "1221.00");
        assert_eq!(rows[1]["remaining_balance"], "0.00");
        assert_eq!(out["total_interest"], "311.91");
    }

    #[test]
    fn a_large_or_endless_lease() {
        let mut asked = json!({"payment_amount": "123456789012345678901.55", "number_of_payments": 1,
                               "discount_rate": "0"});
        let out = schedule_from_json(&asked).unwrap();
        assert_eq!(out["total_lease_liability"], "123456789012345678901.55");
        asked["number_of_payments"] = json!(12001);
        assert!(schedule_from_json(&asked).is_err());
        asked["number_of_payments"] = json!(0);
        assert!(schedule_from_json(&asked).is_err());
    }

    #[test]
    fn an_extension_is_likely_when_there_is_something_to_lose() {
        let likely = |incentive: &str, intent: &str, rent: &str| {
            let asked = json!({"renewal_option_years": 3, "market_rent_annual": "1000",
                "current_rent_annual": rent, "economic_incentives": incentive,
                "business_use_intent": intent});
            extension_from_json(&asked).map(|out| out["renewal_probable"] == true)
        };
        assert_eq!(likely("significant", "continue", "1000"), Ok(true));
        assert_eq!(likely("high", "continue", "1000"), Ok(true));
        assert_eq!(likely("significant", "leave", "1000"), Ok(false));
        assert_eq!(likely("moderate", "leave", "899"), Ok(true));
        assert_eq!(likely("moderate", "continue", "900"), Ok(false));
        assert!(likely("much", "continue", "900").is_err());
    }

    #[test]
    fn only_a_payment_that_follows_an_index_is_owed() {
        let asked = |kind: &str| {
            variable_from_json(&json!({"lease_id": "L1", "variable_payment_type": kind,
                "base_amount": "1000", "variable_rate": "0.08", "usage_measure": "3"}))
        };
        let index = asked("index_rate").unwrap();
        assert_eq!(index["variable_lease_payment"], "1080.00");
        assert_eq!(index["recognition"], "included in lease liability");
        let sales = asked("percentage_of_sales").unwrap();
        assert_eq!(sales["variable_lease_payment"], "0.80");
        assert_eq!(sales["recognition"], "expensed as incurred");
        assert_eq!(
            asked("usage_based").unwrap()["variable_lease_payment"],
            "3000.00"
        );
        assert!(asked("other").is_err());
    }

    fn sale() -> Value {
        // the example that comes with the standard
        json!({"sale_price": "2000000", "carrying_amount": "1000000", "fair_value": "1800000",
               "lease_payment": "120000", "lease_term": 18, "discount_rate": "0.045",
               "payment_frequency": "annual", "transfer_is_sale": true})
    }

    #[test]
    fn a_seller_who_rents_back_earns_on_what_it_gave_up() {
        let out = sale_and_leaseback_from_json(&sale()).unwrap();
        assert_eq!(out["financial_liability"], "200000.00");
        assert_eq!(out["lease_liability"], "1259199.02");
        assert_eq!(out["right_of_use_asset_recognized"], "699555.01");
        assert_eq!(out["gain_recognized_immediately"], "240355.99");
        assert_eq!(out["gain_deferred"], "559644.01");
    }

    #[test]
    fn without_a_sale_the_price_is_a_loan() {
        let mut asked = sale();
        asked["transfer_is_sale"] = json!(false);
        let out = sale_and_leaseback_from_json(&asked).unwrap();
        assert_eq!(out["financial_liability"], "2000000.00");
        assert_eq!(out["right_of_use_asset_recognized"], "1000000.00");
        assert_eq!(out["gain_recognized_immediately"], "0.00");
        asked["transfer_is_sale"] = Value::Null;
        assert!(sale_and_leaseback_from_json(&asked).is_err());
    }
}
