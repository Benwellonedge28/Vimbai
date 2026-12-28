#![forbid(unsafe_code)]
//! What is taken from pay, and what the employer pays on top of it.
//!
//! Every tax and contribution is the caller's: its name, its rate, who pays it and up to what pay it counts. No country's
//! rates are written here, so a rate nobody sent is asked for and never filled in. The answer is a calculation; it does
//! not show that anyone was paid.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use vimbai_common::figures::{from_zero_to, not_below_zero, read, text};
use vimbai_common::Money;

/// Who bears a tax or contribution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PaidBy {
    #[default]
    Employee,
    Employer,
}

/// A tax or contribution at one rate. `earnings_limit` is the pay above which nothing more is charged.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Charge {
    pub name: String,
    pub rate: Money,
    #[serde(default)]
    pub earnings_limit: Option<Money>,
    #[serde(default)]
    pub paid_by: PaidBy,
}

impl Charge {
    pub fn check(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("every tax needs a name".to_string());
        }
        from_zero_to(&self.rate, 1, &format!("the rate of {}", self.name))?;
        match &self.earnings_limit {
            Some(limit) => not_below_zero(limit, &format!("the earnings limit of {}", self.name)),
            None => Ok(()),
        }
    }

    /// The charge on `pay`, to the cent. `paid_before` is what the person already earned in the time the limit covers.
    pub fn on(&self, pay: &Money, paid_before: &Money) -> Money {
        let counted = match &self.earnings_limit {
            None => pay.clone(),
            Some(limit) => {
                let room = limit.minus(paid_before).max_zero();
                if *pay > room {
                    room
                } else {
                    pay.clone()
                }
            }
        };
        counted.times(&self.rate).round(2)
    }
}

fn check_charges(charges: &[Charge]) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for charge in charges {
        charge.check()?;
        if !names.insert(charge.name.as_str()) {
            return Err(format!("{} is there twice", charge.name));
        }
    }
    Ok(())
}

/// Adds an amount to a named total.
fn add(totals: &mut BTreeMap<String, Money>, name: &str, amount: &Money) {
    let total = totals.entry(name.to_string()).or_default();
    *total = total.plus(amount);
}

fn shown(totals: &BTreeMap<String, Money>) -> Value {
    totals
        .iter()
        .map(|(name, amount)| (name.clone(), text(amount, 2)))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// The charges on one amount of pay: those the employee bears, then those the employer bears.
fn charged(
    charges: &[Charge],
    pay: &Money,
    paid_before: &Money,
) -> (BTreeMap<String, Money>, BTreeMap<String, Money>) {
    let (mut employee, mut employer) = (BTreeMap::new(), BTreeMap::new());
    for charge in charges {
        let side = match charge.paid_by {
            PaidBy::Employee => &mut employee,
            PaidBy::Employer => &mut employer,
        };
        add(side, &charge.name, &charge.on(pay, paid_before));
    }
    (employee, employer)
}

/// Pay for a list of people: `payroll-run`.
///
/// `deductions` beside `employees` come off everyone; a person's own come off that person as well.
pub fn run_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Employee {
        employee_id: String,
        gross_pay: Money,
        #[serde(default)]
        paid_before: Money,
        #[serde(default)]
        deductions: BTreeMap<String, Money>,
    }
    #[derive(Deserialize)]
    struct Request {
        employees: Vec<Employee>,
        taxes: Vec<Charge>,
        #[serde(default)]
        deductions: BTreeMap<String, Money>,
    }

    let request: Request = read(payload)?;
    check_charges(&request.taxes)?;

    let (mut gross, mut deducted, mut taxed, mut net) = Default::default();
    let mut employer = BTreeMap::new();
    let mut pays = Vec::new();
    for person in &request.employees {
        let who = &person.employee_id;
        not_below_zero(&person.gross_pay, &format!("the pay of {who}"))?;
        not_below_zero(&person.paid_before, &format!("the earlier pay of {who}"))?;
        let mut deductions = BTreeMap::new();
        for (name, amount) in request.deductions.iter().chain(&person.deductions) {
            not_below_zero(amount, &format!("{name} of {who}"))?;
            add(&mut deductions, name, &amount.round(2));
        }
        let pay = person.gross_pay.round(2);
        let (taxes, on_top) = charged(&request.taxes, &pay, &person.paid_before);
        let tax = Money::sum(taxes.values());
        let deduction = Money::sum(deductions.values());
        let left = pay.minus(&tax).minus(&deduction);
        not_below_zero(&left, &format!("what is left of the pay of {who}"))?;

        pays.push(json!({
            "employee_id": who,
            "gross_pay": text(&pay, 2),
            "deductions": shown(&deductions),
            "taxes": shown(&taxes),
            "employer_charges": shown(&on_top),
            "net_pay": text(&left, 2),
        }));
        for (total, amount) in [
            (&mut gross, &pay),
            (&mut deducted, &deduction),
            (&mut taxed, &tax),
            (&mut net, &left),
        ] {
            *total = Money::plus(total, amount);
        }
        for (name, amount) in &on_top {
            add(&mut employer, name, amount);
        }
    }

    let on_top = Money::sum(employer.values());
    Ok(json!({
        "total_gross": text(&gross, 2),
        "total_deductions": text(&deducted, 2),
        "total_taxes": text(&taxed, 2),
        "total_net": text(&net, 2),
        "employer_charges": shown(&employer),
        "total_employer_charges": text(&on_top, 2),
        "total_cost": text(&gross.plus(&on_top), 2),
        "employee_pays": pays,
        "status": "calculated",
    }))
}

/// The taxes on one amount of pay: `payroll-taxes`.
pub fn taxes_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        gross_wages: Money,
        #[serde(default)]
        paid_before: Money,
        taxes: Vec<Charge>,
    }

    let request: Request = read(payload)?;
    check_charges(&request.taxes)?;
    not_below_zero(&request.gross_wages, "gross_wages")?;
    not_below_zero(&request.paid_before, "paid_before")?;
    let (employee, employer) = charged(&request.taxes, &request.gross_wages, &request.paid_before);
    let withheld = Money::sum(employee.values());
    let on_top = Money::sum(employer.values());
    Ok(json!({
        "gross_wages": text(&request.gross_wages, 2),
        "withheld": shown(&employee),
        "total_withheld": text(&withheld, 2),
        "employer_charges": shown(&employer),
        "total_employer_charges": text(&on_top, 2),
        "total_taxes": text(&withheld.plus(&on_top), 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taxes() -> Value {
        json!([
            {"name": "income tax", "rate": "0.20"},
            {"name": "social security", "rate": "0.045", "earnings_limit": "700"},
            {"name": "social security, employer", "rate": "0.045", "earnings_limit": "700",
             "paid_by": "employer"},
        ])
    }

    #[test]
    fn a_run_takes_off_what_was_sent_and_adds_up() {
        let out = run_from_json(&json!({
            "employees": [
                {"employee_id": "e-1", "gross_pay": "1000", "deductions": {"loan": "50"}},
                {"employee_id": "e-2", "gross_pay": "500"},
            ],
            "taxes": taxes(),
            "deductions": {"union": "10"},
        }))
        .unwrap();
        // 1,000 less 200 tax, 31.50 on the first 700, 60 of deductions
        assert_eq!(out["employee_pays"][0]["net_pay"], "708.50");
        assert_eq!(out["employee_pays"][0]["deductions"]["loan"], "50.00");
        // 500 less 100, 22.50 and 10
        assert_eq!(out["employee_pays"][1]["net_pay"], "367.50");
        assert_eq!(out["total_gross"], "1500.00");
        assert_eq!(out["total_taxes"], "354.00");
        assert_eq!(out["total_deductions"], "70.00");
        assert_eq!(out["total_net"], "1076.00");
        assert_eq!(out["total_employer_charges"], "54.00");
        assert_eq!(out["total_cost"], "1554.00");
        assert_eq!(out["status"], "calculated");
    }

    #[test]
    fn no_rate_and_no_pay_is_filled_in() {
        let people = json!([{"employee_id": "e-1", "gross_pay": "1000"}]);
        let error = run_from_json(&json!({"employees": people})).unwrap_err();
        assert!(error.contains("taxes"), "{error}");
        let error = run_from_json(&json!({"employees": [{"employee_id": "e-1"}], "taxes": []}))
            .unwrap_err();
        assert!(error.contains("gross_pay"), "{error}");
        let untaxed = run_from_json(&json!({"employees": people, "taxes": []})).unwrap();
        assert_eq!(untaxed["total_net"], "1000.00");
        assert_eq!(untaxed["total_cost"], "1000.00");
    }

    #[test]
    fn a_limit_stops_the_charge_and_counts_earlier_pay() {
        let charge = |before: &str, pay: &str| {
            taxes_from_json(
                &json!({"gross_wages": pay, "paid_before": before, "taxes": [
                {"name": "a", "rate": "0.062", "earnings_limit": "1000"}]}),
            )
            .unwrap()["total_taxes"]
                .clone()
        };
        assert_eq!(charge("0", "999"), "61.94");
        assert_eq!(charge("0", "1000"), "62.00");
        assert_eq!(charge("0", "1000000"), "62.00");
        assert_eq!(charge("900", "500"), "6.20");
        assert_eq!(charge("1000", "500"), "0.00");
    }

    #[test]
    fn what_the_employee_and_the_employer_pay_are_kept_apart() {
        let out = taxes_from_json(&json!({"gross_wages": "1000", "taxes": taxes()})).unwrap();
        assert_eq!(out["total_withheld"], "231.50");
        assert_eq!(out["total_employer_charges"], "31.50");
        assert_eq!(out["total_taxes"], "263.00");
    }

    #[test]
    fn a_run_that_cannot_be_right_is_refused() {
        let run = |pay: &str, taxes: Value, deduction: &str| {
            run_from_json(&json!({
                "employees": [{"employee_id": "e-1", "gross_pay": pay}],
                "taxes": taxes, "deductions": {"loan": deduction}}))
        };
        assert!(run("100", json!([]), "101").unwrap_err().contains("e-1"));
        assert!(run("-1", json!([]), "0").is_err());
        assert!(run("100", json!([]), "-1").is_err());
        assert!(run("100", json!([{"name": "a", "rate": "20"}]), "0").is_err());
        assert!(run("100", json!([{"name": "", "rate": "0.2"}]), "0").is_err());
        let twice = json!([{"name": "a", "rate": "0.1"}, {"name": "a", "rate": "0.1"}]);
        assert!(run("100", twice, "0").unwrap_err().contains("twice"));
    }

    #[test]
    fn every_digit_of_a_large_pay_is_kept() {
        let out = taxes_from_json(&json!({
            "gross_wages": "123456789012345678901234567890.10",
            "taxes": [{"name": "a", "rate": "0.1"}]}))
        .unwrap();
        assert_eq!(out["total_taxes"], "12345678901234567890123456789.01");
    }
}
