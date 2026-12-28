//! Cash in several accounts, the conditions of a loan, and what the directors are paid.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{hundredths, percent, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Account {
    #[serde(default)]
    account_id: String,
    #[serde(default)]
    account_name: String,
    balance: Money,
    #[serde(default)]
    currency: String,
    #[serde(default)]
    bank: String,
    #[serde(default)]
    is_pooled: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct PoolRequest {
    #[serde(default)]
    company_id: String,
    accounts: Vec<Account>,
    /// What has to stay outside the pool.
    threshold_amount: Money,
}

/// What could be moved to one central account.
///
/// All the accounts have to be in one currency: amounts in two currencies cannot be added up. Until 2026-12-26 they were.
pub fn pooling_from_json(payload: &Value) -> Result<Value, String> {
    let request: PoolRequest = read(payload)?;
    let all = &request.accounts;
    if let Some(other) = all
        .iter()
        .find(|account| account.currency != all[0].currency)
    {
        return Err(format!(
            "accounts in {} and {}: ask for one currency at a time",
            all[0].currency, other.currency
        ));
    }
    let sum = |pooled: bool| {
        let some = all.iter().filter(|account| account.is_pooled == pooled);
        Money::sum(some.map(|account| &account.balance))
    };
    let (inside, outside) = (sum(true), sum(false));
    let separate = all.iter().filter(|account| !account.is_pooled).count();
    let total = inside.plus(&outside);
    let pooled = percent(&inside, &total);
    let threshold = &request.threshold_amount;
    let excess = outside.minus(threshold).max_zero();

    let lines: Vec<Value> = all
        .iter()
        .map(|account| {
            json!({
                "account_id": account.account_id,
                "account_name": account.account_name,
                "balance": text(&account.balance, 2),
                "currency": account.currency,
                "bank": account.bank,
                "is_pooled": account.is_pooled,
                "surplus_deficit": text(&account.balance.minus(threshold), 2),
            })
        })
        .collect();
    let mut opportunities = Vec::new();
    if !excess.is_zero() {
        opportunities.push(json!({
            "type": "sweep_excess",
            "amount": text(&excess, 2),
            "description": format!("Sweep {} to central pool", excess.to_fixed(2)),
        }));
    }
    if separate > 3 {
        opportunities.push(json!({
            "type": "consolidate_accounts",
            "accounts_to_close": separate - 3,
            "description": "Consider closing redundant accounts",
        }));
    }
    let mut recommendations = Vec::new();
    if pooled
        .as_ref()
        .is_some_and(|part| *part < Money::from_i64(80))
    {
        recommendations.push("Improve pooling efficiency by including more accounts");
    }
    if separate > 5 {
        recommendations.push("Too many non-pooled accounts - consolidate where possible");
    }
    Ok(json!({
        "company_id": request.company_id,
        "pool_summary": {
            "total_accounts": all.len(),
            "pooled_accounts": all.len() - separate,
            "non_pooled_accounts": separate,
            "total_pooled_cash": text(&inside, 2),
            "total_non_pooled_cash": text(&outside, 2),
            "total_cash": text(&total, 2),
            "pooling_efficiency": text_or_null(pooled.as_ref(), 2),
        },
        "account_analysis": lines,
        "optimization_opportunities": opportunities,
        "recommendations": recommendations,
    }))
}

/// The limits in the loan agreement. One that was not sent is the usual one.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Limits {
    debt_to_equity: Money,
    debt_to_ebitda: Money,
    interest_coverage: Money,
    current_ratio: Money,
    tangible_net_worth: Money,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            debt_to_equity: hundredths(200),
            debt_to_ebitda: hundredths(400),
            interest_coverage: hundredths(250),
            current_ratio: hundredths(120),
            tangible_net_worth: hundredths(15),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct CovenantRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    analysis_date: Option<String>,
    total_debt: Money,
    equity: Money,
    ebitda: Money,
    interest_expense: Money,
    current_assets: Money,
    current_liabilities: Money,
    tangible_net_worth: Money,
    total_assets: Money,
    #[serde(default)]
    covenant_limits: Limits,
}

struct Covenant<'a> {
    id: &'a str,
    kind: &'a str,
    description: &'a str,
    name: &'a str,
    part: &'a Money,
    whole: &'a Money,
    limit: &'a Money,
    /// The figure may not be above the limit; otherwise it may not be below it.
    at_most: bool,
    /// Without a whole there is no figure. Is the condition met then?
    met_without: bool,
}

impl Covenant<'_> {
    fn figure(&self) -> Option<Money> {
        if self.at_most && self.part.is_zero() {
            return Some(Money::zero());
        }
        (*self.whole > Money::zero()).then(|| self.part.over(self.whole))
    }

    /// How much is left before the limit; below zero when it was passed.
    fn room(&self) -> Option<Money> {
        self.figure().map(|figure| {
            if self.at_most {
                self.limit.minus(&figure)
            } else {
                figure.minus(self.limit)
            }
        })
    }

    fn is_met(&self) -> bool {
        self.room()
            .map_or(self.met_without, |room| !room.is_negative())
    }

    fn room_in_hundredths(&self) -> Option<Money> {
        self.room().and_then(|room| percent(&room, self.limit))
    }
}

/// The five usual conditions of a loan, each against its limit in `covenant_limits`.
///
/// - debt with no equity or no earnings behind it breaks the condition; the figure is null;
/// - without interest to pay, or without debts that are due soon, there is nothing to cover and the condition is met;
/// - one broken condition is a high risk. More than two with less than a tenth of room are a medium one.
///
/// Until 2026-12-26 the limits could not be sent, and a company with a loss or with negative equity met the conditions on
/// its debt.
pub fn covenants_from_json(payload: &Value) -> Result<Value, String> {
    let request: CovenantRequest = read(payload)?;
    let limits = &request.covenant_limits;
    let covenants = [
        Covenant {
            id: "LEV-001",
            kind: "Leverage",
            description: "Debt to Equity ratio covenant",
            name: "Debt/Equity",
            part: &request.total_debt,
            whole: &request.equity,
            limit: &limits.debt_to_equity,
            at_most: true,
            met_without: false,
        },
        Covenant {
            id: "LEV-002",
            kind: "Leverage",
            description: "Debt to EBITDA ratio covenant",
            name: "Debt/EBITDA",
            part: &request.total_debt,
            whole: &request.ebitda,
            limit: &limits.debt_to_ebitda,
            at_most: true,
            met_without: false,
        },
        Covenant {
            id: "COV-001",
            kind: "Coverage",
            description: "Interest coverage ratio covenant",
            name: "Interest Coverage",
            part: &request.ebitda,
            whole: &request.interest_expense,
            limit: &limits.interest_coverage,
            at_most: false,
            met_without: true,
        },
        Covenant {
            id: "LIQ-001",
            kind: "Liquidity",
            description: "Current ratio covenant",
            name: "Current Ratio",
            part: &request.current_assets,
            whole: &request.current_liabilities,
            limit: &limits.current_ratio,
            at_most: false,
            met_without: true,
        },
        Covenant {
            id: "TNW-001",
            kind: "Net Worth",
            description: "Minimum tangible net worth",
            name: "TNW/Total Assets",
            part: &request.tangible_net_worth,
            whole: &request.total_assets,
            limit: &limits.tangible_net_worth,
            at_most: false,
            met_without: false,
        },
    ];
    let broken = covenants.iter().filter(|one| !one.is_met()).count();
    let tenth = Money::from_i64(10);
    let close = |one: &&Covenant| match one.room_in_hundredths() {
        Some(room) => room < tenth,
        None => !one.is_met(),
    };
    let close = covenants.iter().filter(close).count();
    let lines: Vec<Value> = covenants
        .iter()
        .map(|one| {
            json!({
                "covenant_id": one.id,
                "covenant_type": one.kind,
                "description": one.description,
                "metrics": [{
                    "name": one.name,
                    "actual_value": text_or_null(one.figure().as_ref(), 4),
                    "threshold": one.limit,
                    "operator": if one.at_most { "<=" } else { ">=" },
                    "compliant": one.is_met(),
                    "headroom": text_or_null(one.room().as_ref(), 4),
                    "headroom_percentage": text_or_null(one.room_in_hundredths().as_ref(), 2),
                }],
            })
        })
        .collect();

    let mut recommendations = Vec::new();
    if broken > 0 {
        recommendations.push("URGENT: Covenant breach detected - engage with lenders immediately");
    }
    let leverage = &covenants[1];
    let near = leverage
        .limit
        .times(&Money::from_i64(7))
        .over(&Money::from_i64(8));
    if leverage
        .figure()
        .map_or(!leverage.is_met(), |figure| figure > near)
    {
        recommendations.push("Approaching leverage limit - consider debt reduction strategies");
    }
    let near = covenants[2].limit.times(&hundredths(120));
    if covenants[2].figure().is_some_and(|figure| figure < near) {
        recommendations
            .push("Interest coverage declining - monitor closely and consider refinancing");
    }
    Ok(json!({
        "company_id": request.company_id,
        "analysis_date": request.analysis_date,
        "covenants": lines,
        "overall_compliance": broken == 0,
        "covenant_count": covenants.len(),
        "compliant_count": covenants.len() - broken,
        "breached_count": broken,
        "warning_count": close,
        "breach_risk": match (broken, close) {
            (0, 0..=2) => "LOW",
            (0, _) => "MEDIUM",
            _ => "HIGH",
        },
        "recommendations": recommendations,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Director {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    role: String,
    #[serde(default)]
    base_salary: Option<Money>,
    #[serde(default)]
    bonuses: Option<Money>,
    #[serde(default)]
    share_options_value: Option<Money>,
    #[serde(default)]
    pension_contributions: Option<Money>,
    #[serde(default)]
    benefits: Option<Money>,
}

impl Director {
    /// The five things that have to be disclosed for each director.
    fn parts(&self) -> [(&'static str, Option<&Money>); 5] {
        [
            ("base_salary", self.base_salary.as_ref()),
            ("bonuses", self.bonuses.as_ref()),
            ("share_options_value", self.share_options_value.as_ref()),
            ("pension_contributions", self.pension_contributions.as_ref()),
            ("benefits", self.benefits.as_ref()),
        ]
    }
}

#[derive(Debug, Clone, Deserialize)]
struct EmolumentsRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    directors: Vec<Director>,
    #[serde(default)]
    highest_paid_director: Option<String>,
    #[serde(default)]
    total_staff_costs: Option<Money>,
    #[serde(default)]
    employee_count: Option<u32>,
}

/// What the directors were paid, and whether everything about it was disclosed.
///
/// - `disclosure_gaps` names what is missing: a name, a role, or one of the five parts of the pay. A part that is nothing
///   has to be sent as 0. It also says when somebody else was named as the best paid. Only without gaps is the disclosure
///   complete;
/// - `ceo_pay_ratio` is the best paid director over what an employee costs on average.
///
/// Until 2026-12-26 the disclosure was compared with itself, so it was always complete, and the ratio compared the best
/// paid director with the other directors.
pub fn emoluments_from_json(payload: &Value) -> Result<Value, String> {
    let request: EmolumentsRequest = read(payload)?;
    let mut gaps = Vec::new();
    let mut lines = Vec::new();
    let mut paid: Vec<(&str, Money)> = Vec::new();
    for (place, director) in request.directors.iter().enumerate() {
        let who = if director.id.is_empty() {
            format!("director {}", place + 1)
        } else {
            director.id.clone()
        };
        let mut line = json!({
            "director_id": director.id,
            "director_name": director.name,
            "role": director.role,
        });
        for (field, sent) in [("name", &director.name), ("role", &director.role)] {
            if sent.trim().is_empty() {
                gaps.push(format!("{who}: {field}"));
            }
        }
        for (field, sent) in director.parts() {
            if sent.is_none() {
                gaps.push(format!("{who}: {field}"));
            }
            line[field] = text_or_null(sent, 2);
        }
        let total = Money::sum(director.parts().into_iter().filter_map(|part| part.1));
        line["total_emoluments"] = text(&total, 2);
        lines.push(line);
        paid.push((&director.id, total));
    }
    let total = Money::sum(paid.iter().map(|one| &one.1));
    let highest = paid.iter().map(|one| &one.1).max();
    if let (Some(named), Some(highest)) = (&request.highest_paid_director, highest) {
        if !paid.iter().any(|(id, pay)| id == named && pay == highest) {
            gaps.push(format!(
                "highest_paid_director: {named} is not the best paid"
            ));
        }
    }
    if paid.is_empty() {
        gaps.push("directors: none were sent".to_string());
    }
    let average = ratio(&total, &Money::from_i64(paid.len() as i64));
    let staff = request.total_staff_costs.as_ref();
    let people = Money::from_i64(i64::from(request.employee_count.unwrap_or(0)));
    let employee = staff.and_then(|costs| ratio(costs, &people));
    let times = highest
        .zip(employee.as_ref())
        .and_then(|(pay, cost)| ratio(pay, cost));
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "director_emoluments": lines,
        "total_emoluments": text(&total, 2),
        "highest_paid": text_or_null(highest, 2),
        "average_emoluments": text_or_null(average.as_ref(), 2),
        "emoluments_to_staff_costs": text_or_null(staff.and_then(|costs| ratio(&total, costs)).as_ref(), 4),
        "ceo_pay_ratio": text_or_null(times.as_ref(), 2),
        "disclosure_compliant": gaps.is_empty(),
        "disclosure_gaps": gaps,
        "recommendations": [
            "Ensure all director emoluments are fully disclosed",
            "Include equity-settled share-based payments at fair value",
            "Disclose performance criteria for bonus payments",
            "Consider CEO pay ratio disclosure per regulatory requirements",
        ],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pool(threshold: i64, accounts: &[(i64, bool)]) -> Value {
        let accounts: Vec<Value> = accounts
            .iter()
            .map(|(balance, pooled)| json!({ "balance": balance, "currency": "USD", "is_pooled": pooled }))
            .collect();
        json!({ "company_id": "C1", "threshold_amount": threshold, "accounts": accounts })
    }

    #[test]
    fn what_lies_outside_the_pool_above_the_limit_is_swept() {
        let quiet = pool(100, &[(500, true), (150, true), (40, false), (-20, false)]);
        let quiet = pooling_from_json(&quiet).unwrap();
        assert_eq!(quiet["pool_summary"]["total_cash"], "670.00");
        assert_eq!(quiet["pool_summary"]["pooling_efficiency"], "97.01");
        assert_eq!(quiet["account_analysis"][3]["surplus_deficit"], "-120.00");
        assert_eq!(quiet["optimization_opportunities"], json!([]));
        assert_eq!(quiet["recommendations"], json!([]));

        let thin = pool(
            50,
            &[
                (100, true),
                (60, false),
                (40, false),
                (20, false),
                (10, false),
            ],
        );
        let thin = pooling_from_json(&thin).unwrap();
        assert_eq!(thin["pool_summary"]["pooling_efficiency"], "43.48");
        let sweep = &thin["optimization_opportunities"][0];
        assert_eq!(sweep["amount"], "80.00");
        assert_eq!(sweep["description"], "Sweep 80.00 to central pool");
        assert_eq!(
            thin["optimization_opportunities"][1]["accounts_to_close"],
            1
        );
        assert_eq!(thin["recommendations"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn two_currencies_are_not_added_up() {
        let mut asked = pool(0, &[(1, true), (2, false)]);
        asked["accounts"][1]["currency"] = json!("ZWG");
        assert!(pooling_from_json(&asked)
            .unwrap_err()
            .contains("USD and ZWG"));
        assert!(
            pooling_from_json(&pool(0, &[])).unwrap()["pool_summary"]["pooling_efficiency"]
                .is_null()
        );
    }

    fn loan(changed: &[(&str, i64)]) -> Value {
        let mut asked = json!({
            "company_id": "C1", "total_debt": 600, "ebitda": 200, "interest_expense": 50, "current_assets": 400,
            "current_liabilities": 300, "tangible_net_worth": 350, "total_assets": 1200, "equity": 300,
        });
        for (field, amount) in changed {
            asked[*field] = json!(amount);
        }
        covenants_from_json(&asked).unwrap()
    }

    #[test]
    fn a_condition_that_is_met_exactly_is_met_and_warned_about() {
        let out = loan(&[]);
        assert_eq!(out["overall_compliance"], true);
        assert_eq!(
            (&out["compliant_count"], &out["warning_count"]),
            (&json!(5), &json!(1))
        );
        assert_eq!(out["breach_risk"], "LOW");
        let metric = |place: usize| &out["covenants"][place]["metrics"][0];
        assert_eq!(metric(0)["actual_value"], "2.0000");
        assert_eq!(metric(0)["headroom_percentage"], "0.00");
        assert_eq!(metric(2)["headroom_percentage"], "60.00");
        assert_eq!(metric(3)["actual_value"], "1.3333");
        assert_eq!(out["recommendations"], json!([]));
    }

    #[test]
    fn a_broken_condition_is_a_high_risk() {
        let out = loan(&[
            ("total_debt", 900),
            ("ebitda", 150),
            ("interest_expense", 60),
            ("current_assets", 200),
            ("tangible_net_worth", 100),
        ]);
        assert_eq!(
            (&out["breached_count"], &out["compliant_count"]),
            (&json!(4), &json!(1))
        );
        assert_eq!(out["breach_risk"], "HIGH");
        assert_eq!(out["recommendations"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn debt_with_nothing_behind_it_breaks_the_condition() {
        let out = loan(&[("equity", -300), ("ebitda", 0), ("interest_expense", 0)]);
        let metric = |place: usize| &out["covenants"][place]["metrics"][0];
        for place in [0, 1] {
            assert_eq!(metric(place)["compliant"], false);
            assert!(metric(place)["actual_value"].is_null());
        }
        // no interest, so there is nothing to cover
        assert_eq!(metric(2)["compliant"], true);
        let free = loan(&[("total_debt", 0), ("equity", 0)]);
        assert_eq!(free["covenants"][0]["metrics"][0]["compliant"], true);
    }

    #[test]
    fn the_limits_are_those_of_the_agreement() {
        let mut asked = json!({
            "total_debt": 600, "ebitda": 200, "interest_expense": 50, "current_assets": 400, "current_liabilities": 300,
            "tangible_net_worth": 350, "total_assets": 1200, "equity": 300,
            "covenant_limits": { "debt_to_equity": "1.5" },
        });
        let out = covenants_from_json(&asked).unwrap();
        assert_eq!(out["breached_count"], 1);
        assert_eq!(out["covenants"][0]["metrics"][0]["headroom"], "-0.5000");
        asked["covenant_limits"] = json!({ "debt_equity": "1.5" });
        assert!(covenants_from_json(&asked)
            .unwrap_err()
            .contains("debt_equity"));
    }

    fn pay() -> Value {
        json!({
            "company_id": "C1", "period": "FY2026", "highest_paid_director": "D1", "employee_count": 100,
            "total_staff_costs": 2000000,
            "directors": [
                { "id": "D1", "name": "Sam", "role": "CEO", "base_salary": 120000, "bonuses": 40000,
                  "share_options_value": 20000, "pension_contributions": 12000, "benefits": 8000 },
                { "id": "D2", "name": "Ada", "role": "CFO", "base_salary": 90000, "bonuses": 10000,
                  "share_options_value": 0, "pension_contributions": 9000, "benefits": 5000 },
            ],
        })
    }

    #[test]
    fn the_pay_of_the_directors_is_added_up() {
        let out = emoluments_from_json(&pay()).unwrap();
        assert_eq!(out["total_emoluments"], "314000.00");
        assert_eq!(out["highest_paid"], "200000.00");
        assert_eq!(out["average_emoluments"], "157000.00");
        assert_eq!(out["emoluments_to_staff_costs"], "0.1570");
        // an employee costs 20,000 on average
        assert_eq!(out["ceo_pay_ratio"], "10.00");
        assert_eq!(out["disclosure_compliant"], true);
        assert_eq!(out["disclosure_gaps"], json!([]));
    }

    #[test]
    fn what_was_not_disclosed_is_named() {
        let mut asked = pay();
        asked["highest_paid_director"] = json!("D2");
        asked["directors"][1]["bonuses"] = Value::Null;
        asked["directors"][1]["role"] = json!(" ");
        let out = emoluments_from_json(&asked).unwrap();
        assert_eq!(out["disclosure_compliant"], false);
        let gaps = [
            "D2: role",
            "D2: bonuses",
            "highest_paid_director: D2 is not the best paid",
        ];
        assert_eq!(out["disclosure_gaps"], json!(gaps));
        assert!(out["director_emoluments"][1]["bonuses"].is_null());
        let nobody = emoluments_from_json(&json!({ "directors": [] })).unwrap();
        assert_eq!(nobody["disclosure_compliant"], false);
        assert!(nobody["ceo_pay_ratio"].is_null());
    }
}
