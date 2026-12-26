#![forbid(unsafe_code)]
//! The journal of a payroll: PAYE, NSSA, pension, medical aid and other deductions, with the employer's own
//! contributions.
//!
//! Every rate is asked for. PAYE goes by bands in most countries, so a person's PAYE may be sent as an amount in place of
//! a rate. The lines are a proposal: nothing is posted here.

use serde::Deserialize;
use serde_json::{json, Value};

use vimbai_common::figures::{not_below_zero, read, text};
use vimbai_common::Money;

use crate::payroll::{Charge, PaidBy};

#[derive(Debug, Deserialize)]
struct Employee {
    #[serde(default)]
    employee_id: String,
    #[serde(default)]
    employee_name: String,
    gross_salary: Money,
    paye: Option<Money>,
    paye_rate: Option<Money>,
    nassa_rate: Option<Money>,
    pension_rate: Option<Money>,
    #[serde(default)]
    medical_aid: Money,
    #[serde(default)]
    other_deductions: Money,
}

impl Employee {
    fn name(&self, position: usize) -> String {
        [&self.employee_name, &self.employee_id]
            .into_iter()
            .find(|name| !name.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| format!("employee {}", position + 1))
    }
}

#[derive(Debug, Deserialize)]
struct Request {
    company_id: String,
    period: String,
    employees: Vec<Employee>,
    /// The pay above which no NSSA is charged, for the employee and for the employer.
    nassa_earnings_limit: Option<Money>,
    employer_pension_rate: Option<Money>,
    employer_nassa_rate: Option<Money>,
}

/// A rate as a charge, or the name of the rate that is missing.
fn charge(
    rate: &Option<Money>,
    name: &str,
    whose: &str,
    limit: &Option<Money>,
) -> Result<Charge, String> {
    let rate = rate
        .clone()
        .ok_or_else(|| format!("{name} of {whose} is needed: send 0 when nothing is charged"))?;
    let charge = Charge {
        name: format!("{name} of {whose}"),
        rate,
        earnings_limit: limit.clone(),
        paid_by: PaidBy::Employee,
    };
    charge.check()?;
    Ok(charge)
}

fn paye(person: &Employee, who: &str) -> Result<Money, String> {
    match (&person.paye, &person.paye_rate) {
        (Some(_), Some(_)) => Err(format!("send paye or paye_rate for {who}, not both")),
        (Some(amount), None) => {
            not_below_zero(amount, &format!("paye of {who}"))?;
            Ok(amount.round(2))
        }
        (None, rate) => Ok(charge(rate, "paye_rate", who, &None)?
            .on(&person.gross_salary.round(2), &Money::zero())),
    }
}

/// `payroll-accounting-process`: the totals of a payroll and the journal that books it.
///
/// Each person's figures are rounded to the cent before they are added, so the journal is the sum of the payslips and its
/// two sides are equal.
pub fn process_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let limit = &request.nassa_earnings_limit;
    let none = Money::zero();
    let (mut gross, mut net, mut total_paye) = (none.clone(), none.clone(), none.clone());
    let (mut nassa, mut pension, mut medical) = (none.clone(), none.clone(), none.clone());
    let (mut other, mut employer_pension, mut employer_nassa) =
        (none.clone(), none.clone(), none.clone());
    let employer = "the employer";
    let own_pension = charge(
        &request.employer_pension_rate,
        "employer_pension_rate",
        employer,
        &None,
    )?;
    let own_nassa = charge(
        &request.employer_nassa_rate,
        "employer_nassa_rate",
        employer,
        limit,
    )?;

    for (position, person) in request.employees.iter().enumerate() {
        let who = person.name(position);
        for (amount, name) in [
            (&person.gross_salary, "gross_salary"),
            (&person.medical_aid, "medical_aid"),
            (&person.other_deductions, "other_deductions"),
        ] {
            not_below_zero(amount, &format!("{name} of {who}"))?;
        }
        let pay = person.gross_salary.round(2);
        let taken = [
            paye(person, &who)?,
            charge(&person.nassa_rate, "nassa_rate", &who, limit)?.on(&pay, &none),
            charge(&person.pension_rate, "pension_rate", &who, &None)?.on(&pay, &none),
            person.medical_aid.round(2),
            person.other_deductions.round(2),
        ];
        let left = pay.minus(&Money::sum(&taken));
        not_below_zero(&left, &format!("what is left of the pay of {who}"))?;

        let totals = [
            &mut total_paye,
            &mut nassa,
            &mut pension,
            &mut medical,
            &mut other,
        ];
        for (total, amount) in totals.into_iter().zip(&taken) {
            *total = total.plus(amount);
        }
        gross = gross.plus(&pay);
        net = net.plus(&left);
        employer_pension = employer_pension.plus(&own_pension.on(&pay, &none));
        employer_nassa = employer_nassa.plus(&own_nassa.on(&pay, &none));
    }

    let debit = |account: &str, amount: &Money| json!({"account": account, "debit": text(amount, 2), "credit": "0.00"});
    let credit = |account: &str, amount: &Money| json!({"account": account, "debit": "0.00", "credit": text(amount, 2)});
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "employee_count": request.employees.len(),
        "total_gross": text(&gross, 2),
        "total_net": text(&net, 2),
        "total_paye": text(&total_paye, 2),
        "total_nassa": text(&nassa, 2),
        "total_pension": text(&pension, 2),
        "total_medical": text(&medical, 2),
        "total_other_deductions": text(&other, 2),
        "employer_pension": text(&employer_pension, 2),
        "employer_nassa": text(&employer_nassa, 2),
        "total_cost_to_company": text(&gross.plus(&employer_pension).plus(&employer_nassa), 2),
        "journal_entries": [
            debit("Salaries Expense", &gross),
            debit("Pension Expense", &employer_pension),
            debit("NSSA Expense", &employer_nassa),
            credit("PAYE Payable", &total_paye),
            credit("NSSA Payable", &nassa.plus(&employer_nassa)),
            credit("Pension Payable", &pension.plus(&employer_pension)),
            credit("Medical Aid Payable", &medical),
            // held for somebody else, such as a staff loan or union dues, so it is owed onward
            credit("Other Deductions Payable", &other),
            credit("Salaries Payable", &net),
        ],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(more: Value) -> Value {
        let mut person = json!({"employee_id": "e-1", "gross_salary": "1000", "paye_rate": "0.2",
            "nassa_rate": "0.045", "pension_rate": "0.05"});
        for (key, value) in more.as_object().unwrap() {
            person[key] = value.clone();
        }
        person
    }

    fn process(people: Value, more: Value) -> Result<Value, String> {
        let mut request = json!({"company_id": "c-1", "period": "2026-11", "employees": people,
            "employer_pension_rate": "0.06", "employer_nassa_rate": "0.045"});
        for (key, value) in more.as_object().unwrap() {
            request[key] = value.clone();
        }
        process_from_json(&request)
    }

    fn sides(out: &Value) -> (Money, Money) {
        let side = |key: &str| {
            let lines = out["journal_entries"].as_array().unwrap();
            let amounts: Vec<Money> = lines
                .iter()
                .map(|line| Money::from_json(&line[key]).unwrap())
                .collect();
            Money::sum(&amounts)
        };
        (side("debit"), side("credit"))
    }

    #[test]
    fn the_journal_is_the_sum_of_the_payslips_and_balances() {
        let people = json!([
            person(json!({"medical_aid": "30", "other_deductions": "20"})),
            person(json!({"employee_id": "e-2", "gross_salary": "333.33"})),
        ]);
        let out = process(people, json!({})).unwrap();
        assert_eq!(out["total_gross"], "1333.33");
        assert_eq!(out["total_paye"], "266.67");
        assert_eq!(out["total_nassa"], "60.00");
        assert_eq!(out["total_pension"], "66.67");
        assert_eq!(out["total_net"], "889.99");
        assert_eq!(out["employer_pension"], "80.00");
        assert_eq!(out["employer_nassa"], "60.00");
        assert_eq!(out["total_cost_to_company"], "1473.33");
        let (debits, credits) = sides(&out);
        assert_eq!(debits, credits);
        assert_eq!(debits, Money::parse("1473.33").unwrap());
    }

    #[test]
    fn a_rate_nobody_sent_is_asked_for() {
        for rate in ["paye_rate", "nassa_rate", "pension_rate"] {
            let error = process(json!([person(json!({rate: null}))]), json!({})).unwrap_err();
            assert!(error.contains(rate) && error.contains("e-1"), "{error}");
        }
        for rate in ["employer_pension_rate", "employer_nassa_rate"] {
            let error = process(json!([]), json!({rate: null})).unwrap_err();
            assert!(error.contains(rate), "{error}");
        }
        let none = json!({"employer_pension_rate": "0", "employer_nassa_rate": "0"});
        let out = process(json!([person(json!({}))]), none).unwrap();
        assert_eq!(out["total_cost_to_company"], "1000.00");
    }

    #[test]
    fn paye_can_be_the_amount_from_the_tax_bands() {
        let banded = json!({"paye_rate": null, "paye": "170.50"});
        let out = process(json!([person(banded)]), json!({})).unwrap();
        assert_eq!(out["total_paye"], "170.50");
        let both = process(json!([person(json!({"paye": "1"}))]), json!({}));
        assert!(both.unwrap_err().contains("not both"));
    }

    #[test]
    fn nssa_stops_at_its_limit_for_both_sides() {
        let out = process(
            json!([person(json!({})), person(json!({"gross_salary": "500"}))]),
            json!({"nassa_earnings_limit": "700"}),
        )
        .unwrap();
        // 4.5% of 700 and of 500
        assert_eq!(out["total_nassa"], "54.00");
        assert_eq!(out["employer_nassa"], "54.00");
    }

    #[test]
    fn a_pay_that_goes_below_nothing_is_refused_by_name() {
        let error = process(
            json!([person(
                json!({"employee_name": "Sam", "other_deductions": "900"})
            )]),
            json!({}),
        )
        .unwrap_err();
        assert!(error.contains("Sam"), "{error}");
        let nameless = json!({"employee_id": "", "medical_aid": "-1"});
        let error = process(json!([person(nameless)]), json!({})).unwrap_err();
        assert!(error.contains("employee 1"), "{error}");
    }

    #[test]
    fn nobody_paid_is_a_journal_of_nothing() {
        let out = process(json!([]), json!({})).unwrap();
        assert_eq!(out["employee_count"], 0);
        assert_eq!(out["total_cost_to_company"], "0.00");
        assert_eq!(out["journal_entries"].as_array().unwrap().len(), 9);
    }

    #[test]
    fn every_digit_of_a_large_salary_is_kept() {
        let large = json!({"gross_salary": "123456789012345678901234567890.12", "paye_rate": "0",
            "nassa_rate": "0", "pension_rate": "0"});
        let out = process(json!([person(large)]), json!({})).unwrap();
        assert_eq!(out["total_net"], "123456789012345678901234567890.12");
    }
}
