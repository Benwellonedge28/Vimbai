//! How the cost of something that cannot be touched, such as a licence, is spread over the years it is used.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    as_sent, from_zero_to, not_below_zero, ratio, read, text, text_or_null,
};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Intangible {
    intangible_id: String,
    #[serde(default)]
    r#type: String,
    cost: Money,
    #[serde(default)]
    residual_value: Money,
    useful_life_years: Option<i64>,
    #[serde(default)]
    accumulated_amortization: Money,
    /// A part of one: 0.25 is a quarter.
    rate: Option<Money>,
    method: String,
}

impl Intangible {
    /// What this year takes, and the years left after it when they can be told.
    ///
    /// A life of 0 is one without an end, and takes nothing. Nothing is taken below the residual value.
    fn year(&self) -> Result<(Money, Option<Money>), String> {
        not_below_zero(&self.cost, "cost")?;
        not_below_zero(&self.residual_value, "residual_value")?;
        not_below_zero(&self.accumulated_amortization, "accumulated_amortization")?;
        let book = self.cost.minus(&self.accumulated_amortization);
        let left = book.minus(&self.residual_value).max_zero();
        match self.method.as_str() {
            "straight_line" => {
                let life = self
                    .useful_life_years
                    .ok_or("useful_life_years is needed for straight_line")?;
                if life < 0 {
                    return Err("useful_life_years cannot be below zero".to_string());
                }
                let each = self
                    .cost
                    .minus(&self.residual_value)
                    .over(&Money::from_i64(life))
                    .max_zero();
                let charge = each.clone().min(left.clone());
                let years = ratio(&left.minus(&charge), &each);
                Ok((charge, years))
            }
            "reducing_balance" | "declining_balance" => {
                let rate = self
                    .rate
                    .as_ref()
                    .ok_or("rate is needed for reducing_balance")?;
                from_zero_to(rate, 1, "rate")?;
                Ok((book.times(rate).max_zero().min(left), None))
            }
            other => Err(format!(
                "Unknown amortization method '{other}': use straight_line or reducing_balance"
            )),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    company_id: String,
    intangibles: Vec<Intangible>,
    period_start: String,
    period_end: String,
}

/// One more year for each. The totals are those of the lines, in whole cents.
pub fn amortization_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Request = read(payload)?;
    let (mut charged, mut books) = (Money::zero(), Money::zero());
    let mut rows = Vec::with_capacity(sent.intangibles.len());
    for asset in &sent.intangibles {
        let (exact, years) = asset
            .year()
            .map_err(|why| format!("{}: {why}", asset.intangible_id))?;
        let charge = exact.round(2);
        let accumulated = asset.accumulated_amortization.plus(&charge);
        let book = asset.cost.minus(&accumulated);
        charged = charged.plus(&charge);
        books = books.plus(&book);
        rows.push(json!({
            "intangible_id": asset.intangible_id,
            "type": asset.r#type,
            "cost": as_sent(&asset.cost),
            "residual_value": as_sent(&asset.residual_value),
            "annual_amortization": text(&charge, 2),
            "monthly_amortization": text(&exact.over(&Money::from_i64(12)), 2),
            "accumulated_amortization": text(&accumulated, 2),
            "net_book_value": text(&book, 2),
            "method": asset.method,
            "remaining_life_years": text_or_null(years.as_ref(), 1),
        }));
    }
    Ok(json!({
        "company_id": sent.company_id,
        "period": {"start": sent.period_start, "end": sent.period_end},
        "total_amortization": text(&charged, 2),
        "total_net_book_value": text(&books, 2),
        "schedules": rows,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(change: Value) -> Result<Value, String> {
        let mut asset = json!({
            "intangible_id": "licence", "cost": 48000, "useful_life_years": 4, "accumulated_amortization": 10000,
            "rate": "0.25", "method": "straight_line"
        });
        for (name, value) in change.as_object().unwrap() {
            asset[name] = value.clone();
        }
        amortization_from_json(&json!({
            "company_id": "c", "period_start": "2026-01-01", "period_end": "2026-12-31", "intangibles": [asset]
        }))
    }

    #[test]
    fn the_same_amount_every_year() {
        let answer = ask(json!({})).unwrap();
        let row = &answer["schedules"][0];
        assert_eq!(row["annual_amortization"], json!("12000.00"));
        assert_eq!(row["monthly_amortization"], json!("1000.00"));
        assert_eq!(row["accumulated_amortization"], json!("22000.00"));
        assert_eq!(row["net_book_value"], json!("26000.00"));
        assert_eq!(row["remaining_life_years"], json!("2.2"));
        assert_eq!(answer["total_amortization"], json!("12000.00"));
    }

    #[test]
    fn a_part_of_what_is_left() {
        let answer = ask(json!({"method": "reducing_balance"})).unwrap();
        let row = &answer["schedules"][0];
        assert_eq!(row["annual_amortization"], json!("9500.00"));
        assert_eq!(row["remaining_life_years"], Value::Null);
    }

    #[test]
    fn nothing_is_taken_below_the_residual_value() {
        let last = ask(json!({"accumulated_amortization": 40000, "residual_value": 4000})).unwrap();
        assert_eq!(
            last["schedules"][0]["annual_amortization"],
            json!("4000.00")
        );
        assert_eq!(last["schedules"][0]["net_book_value"], json!("4000.00"));
        assert_eq!(last["schedules"][0]["remaining_life_years"], json!("0.0"));
        let done = ask(json!({"accumulated_amortization": 48000})).unwrap();
        assert_eq!(done["total_amortization"], json!("0.00"));
        assert_eq!(done["total_net_book_value"], json!("0.00"));
    }

    #[test]
    fn a_life_without_an_end_takes_nothing() {
        let answer = ask(json!({"useful_life_years": 0})).unwrap();
        assert_eq!(answer["total_amortization"], json!("0.00"));
        assert_eq!(answer["schedules"][0]["remaining_life_years"], Value::Null);
    }

    #[test]
    fn what_the_method_needs_has_to_be_sent() {
        assert!(ask(json!({"useful_life_years": null}))
            .unwrap_err()
            .contains("licence"));
        assert!(ask(json!({"method": "reducing_balance", "rate": null})).is_err());
        assert!(ask(json!({"method": "reducing_balance", "rate": 25})).is_err());
        assert!(ask(json!({"method": "reducing"})).is_err());
    }
}
