//! One person's pay, worked out from what was stated for them.

use serde_json::{json, Value};
use vimbai_common::Money;
use vimbai_store::amounts::wire;
use vimbai_store::read::refused;
use vimbai_store::StoreError;

use super::input_snapshot::{Effect, Item, Person, Size};

/// One line of a payslip, with the figure it came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub item: Item,
    pub amount: Money,
}

/// What one person earned, what was taken off, and what they take home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerResult {
    pub person_id: String,
    pub name: String,
    pub lines: Vec<Line>,
    pub gross: Money,
    pub withheld: Money,
    pub net: Money,
    /// What the employer pays on top.
    pub employer: Money,
}

/// Work out one person's pay.
///
/// Each percentage is rounded once, to the money's own smallest coin, on this person's payslip. The run adds up the
/// rounded figures, so what the payslips say and what the run says are the same number.
pub fn work_out(person: &Person, places: i64) -> Result<WorkerResult, StoreError> {
    let gross = person
        .items
        .iter()
        .filter(|item| item.effect == Effect::Earning)
        .fold(Money::zero(), |sum, item| match &item.size {
            Size::Amount(amount) => sum.plus(amount),
            Size::Percent { .. } => sum,
        });
    if gross.is_zero() {
        return Err(refused(&format!(
            "{} earns nothing on this run. Give them an earning or leave them off.",
            person.name
        )));
    }
    let lines: Vec<Line> = person
        .items
        .iter()
        .map(|item| Line {
            amount: match &item.size {
                Size::Amount(amount) => amount.clone(),
                Size::Percent { rate, up_to } => {
                    let base = match up_to {
                        Some(ceiling) if *ceiling < gross => ceiling,
                        _ => &gross,
                    };
                    base.percentage(&rate.over(&Money::from_i64(100)), places)
                }
            },
            item: item.clone(),
        })
        .collect();
    let sum = |effect: Effect| {
        Money::sum(
            lines
                .iter()
                .filter(|line| line.item.effect == effect)
                .map(|line| &line.amount),
        )
    };
    let withheld = sum(Effect::Deduction);
    let employer = sum(Effect::Employer);
    let net = gross.minus(&withheld);
    if net.is_negative() {
        return Err(refused(&format!(
            "The deductions for {} come to {}, which is more than the {} they earn.",
            person.name,
            withheld.to_fixed(places),
            gross.to_fixed(places)
        )));
    }
    Ok(WorkerResult {
        person_id: person.person_id.clone(),
        name: person.name.clone(),
        lines,
        gross,
        withheld,
        net,
        employer,
    })
}

impl WorkerResult {
    /// The payslip as it is stored and answered. A percentage keeps its rate and ceiling beside the figure, so anybody can
    /// check the sum.
    pub fn answer(&self) -> Value {
        let lines: Vec<Value> = self
            .lines
            .iter()
            .map(|line| {
                let mut row = json!({
                    "name": line.item.name,
                    "effect": line.item.effect.word(),
                    "held_for": line.item.held_for,
                    "amount": wire(&line.amount),
                });
                if let Size::Percent { rate, up_to } = &line.item.size {
                    row["percent"] = json!(wire(rate));
                    if let Some(ceiling) = up_to {
                        row["up_to"] = json!(wire(ceiling));
                    }
                }
                row
            })
            .collect();
        json!({
            "person_id": self.person_id,
            "name": self.name,
            "lines": lines,
            "gross": wire(&self.gross),
            "withheld": wire(&self.withheld),
            "net": wire(&self.net),
            "employer": wire(&self.employer),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payroll_runs::input_snapshot::people;

    fn one(items: Value) -> Result<WorkerResult, StoreError> {
        let read = people(&json!({"people": [{"name": "Rudo", "items": items}]}), 2)?;
        work_out(&read[0], 2)
    }

    #[test]
    fn nothing_is_taken_off_that_was_not_stated() {
        let paid = one(json!([{"name": "Salary", "effect": "earning", "amount": "1000.00"}]))
            .expect("worked out");
        assert_eq!(paid.net.to_fixed(2), "1000.00");
        assert!(paid.withheld.is_zero());
        assert!(paid.employer.is_zero());
    }

    #[test]
    fn a_payslip_adds_up_and_the_employers_part_does_not_touch_it() {
        // the master design's own example: 2300 earned, 400 taken off, 1900 taken home, 2450 cost
        let paid = one(json!([
            {"name": "Salary", "effect": "earning", "amount": "2000.00"},
            {"name": "Overtime", "effect": "earning", "amount": "300.00"},
            {"name": "Tax", "effect": "deduction", "held_for": "income_tax", "amount": "250.00"},
            {"name": "Pension", "effect": "deduction", "held_for": "pension", "amount": "100.00"},
            {"name": "Union", "effect": "deduction", "held_for": "other", "amount": "50.00"},
            {"name": "Employer pension", "effect": "employer", "amount": "150.00"},
        ]))
        .expect("worked out");
        assert_eq!(paid.gross.to_fixed(2), "2300.00");
        assert_eq!(paid.withheld.to_fixed(2), "400.00");
        assert_eq!(paid.net.to_fixed(2), "1900.00");
        assert_eq!(paid.gross.plus(&paid.employer).to_fixed(2), "2450.00");
    }

    #[test]
    fn a_percentage_stops_at_its_ceiling() {
        let paid = one(json!([
            {"name": "Salary", "effect": "earning", "amount": "1000.00"},
            {"name": "Social security", "effect": "deduction", "held_for": "social_security",
             "percent": "4.5", "up_to": "700.00"},
        ]))
        .expect("worked out");
        assert_eq!(paid.withheld.to_fixed(2), "31.50");
    }

    #[test]
    fn deductions_beyond_the_pay_are_refused_by_name() {
        let error = one(json!([
            {"name": "Salary", "effect": "earning", "amount": "100.00"},
            {"name": "Loan", "effect": "deduction", "held_for": "other", "amount": "120.00"},
        ]))
        .expect_err("refused")
        .to_string();
        assert!(
            error.contains("Rudo") && error.contains("120.00") && error.contains("100.00"),
            "{error}"
        );
    }

    #[test]
    fn a_figure_that_cannot_be_right_is_refused() {
        let salary = json!({"name": "Salary", "effect": "earning", "amount": "100.00"});
        let tax = |fields: Value| {
            let mut row = json!({"name": "Tax", "effect": "deduction", "held_for": "income_tax"});
            for (key, value) in fields.as_object().expect("fields") {
                row[key] = value.clone();
            }
            row
        };
        for (bad, said) in [
            (tax(json!({})), "either an amount or a percent"),
            (
                tax(json!({"amount": "1", "percent": "1"})),
                "either an amount or a percent",
            ),
            (tax(json!({"amount": "-1"})), "less than nothing"),
            (tax(json!({"amount": "lots"})), ""),
            (tax(json!({"amount": "1.005"})), "more decimal places"),
            (tax(json!({"percent": "101"})), "more than 100"),
            (
                tax(json!({"amount": "1", "held_for": "nobody"})),
                "held for",
            ),
            (tax(json!({"amount": "1", "effect": "gift"})), "earning"),
            (
                json!({"name": "Bonus", "effect": "earning", "percent": "10"}),
                "as an amount",
            ),
            (salary.clone(), "listed twice"),
        ] {
            let error = one(json!([salary, bad.clone()])).expect_err("refused");
            assert!(error.to_string().contains(said), "{bad}: {error}");
        }
    }
}
