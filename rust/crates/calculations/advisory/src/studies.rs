//! Studies: which projects are worth their money, options on shares, related parties, what happened after the year ended, and
//! the money of a household.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{percent, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Project {
    #[serde(default)]
    id: String,
    initial_investment: Money,
    /// What comes in after one year, two years and so on.
    cash_flows: Vec<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct ProjectsRequest {
    #[serde(default)]
    company_id: String,
    discount_rate: Money,
    projects: Vec<Project>,
}

/// The profitability index is what a project brings, counted back to today, over what it costs. A project is worth it when it
/// brings more than it costs. One that costs nothing has no index, and comes last.
pub fn projects_from_json(payload: &Value) -> Result<Value, String> {
    let request: ProjectsRequest = read(payload)?;
    let grows = Money::from_i64(1).plus(&request.discount_rate);
    if grows <= Money::zero() {
        return Err("discount_rate must be above -1".to_string());
    }
    let mut lines = Vec::new();
    let mut ranked = Vec::new();
    for project in &request.projects {
        let costs = &project.initial_investment;
        if costs.is_negative() {
            return Err(format!(
                "project {}: initial_investment is below zero",
                project.id
            ));
        }
        let mut today = Money::from_i64(1);
        let mut brings = Money::zero();
        for flow in &project.cash_flows {
            today = today.over(&grows);
            brings = brings.plus(&flow.times(&today));
        }
        let index = ratio(&brings, costs);
        let accept = brings > *costs;
        lines.push(json!({
            "project_id": project.id,
            "initial_investment": text(costs, 2),
            "pv_of_future_cash_flows": text(&brings, 2),
            "profitability_index": text_or_null(index.as_ref(), 4),
            "npv": text(&brings.minus(costs), 2),
            "accept": accept,
        }));
        ranked.push((project.id.as_str(), index, accept));
    }
    ranked.sort_by(|a, b| b.1.cmp(&a.1));
    let ranking: Vec<Value> = ranked
        .iter()
        .enumerate()
        .map(|(place, (id, index, _))| {
            json!({ "rank": place + 1, "project": id, "pi": text_or_null(index.as_ref(), 4) })
        })
        .collect();
    let mut chosen: Vec<&str> = ranked.iter().filter(|one| one.2).map(|one| one.0).collect();
    if chosen.is_empty() {
        chosen.push("No projects meet acceptance criteria");
    }
    let costs = Money::sum(request.projects.iter().map(|one| &one.initial_investment));
    Ok(json!({
        "company_id": request.company_id,
        "discount_rate": request.discount_rate,
        "project_analysis": lines,
        "total_investment_required": text(&costs, 2),
        "ranking_by_pi": ranking,
        "optimal_portfolio": chosen,
        "recommendations": [
            "Accept all projects with PI > 1.0",
            "Prioritize projects by PI ranking",
            "Consider risk-adjusted returns for projects with similar PI",
        ],
    }))
}

fn certain() -> Money {
    Money::from_i64(1)
}

#[derive(Debug, Clone, Deserialize)]
struct Grant {
    #[serde(default)]
    id: String,
    number_of_options: u64,
    fair_value: Money,
    /// In years. 0 when they are the holder's at once.
    vesting_period: Money,
    #[serde(default = "certain")]
    vesting_probability: Money,
    exercise_price: Money,
    #[serde(default)]
    cash_settled: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct OptionsRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    share_price: Money,
    option_grants: Vec<Grant>,
}

/// Options on shares: what they cost in a year, by IFRS 2, and how many shares they add, by IAS 33.
///
/// - the cost of a grant is spread over the years until the options are the holder's; one without such years costs all of
///   it now;
/// - `dilutive_options` are those worth using. Their holders pay the exercise price, which buys some of the shares back at
///   the price of today: `dilutive_effect` is the whole shares that are left over.
///
/// Until 2026-12-26 `dilutive_effect` was the number of options, and a grant without years had an endless cost.
pub fn share_options_from_json(payload: &Value) -> Result<Value, String> {
    let request: OptionsRequest = read(payload)?;
    let price = &request.share_price;
    let mut lines = Vec::new();
    let (mut total, mut in_shares, mut in_cash) = (Money::zero(), Money::zero(), Money::zero());
    let (mut options, mut added) = (0_u64, Money::zero());
    for grant in &request.option_grants {
        let (years, chance) = (&grant.vesting_period, &grant.vesting_probability);
        if years.is_negative() || chance.is_negative() || *chance > certain() {
            return Err(format!(
                "grant {}: vesting_period is below zero, or vesting_probability is not from 0 to 1",
                grant.id
            ));
        }
        let number = Money::from_u64(grant.number_of_options);
        let cost = number.times(&grant.fair_value);
        total = total.plus(&cost);
        let expected = cost.times(chance);
        let yearly = ratio(&expected, years).unwrap_or(expected);
        if grant.cash_settled {
            in_cash = in_cash.plus(&yearly);
        } else {
            in_shares = in_shares.plus(&yearly);
            if *price > grant.exercise_price {
                options = options.saturating_add(grant.number_of_options);
                let gain = price.minus(&grant.exercise_price).times(&number);
                added = added.plus(&gain.over(price));
            }
        }
        lines.push(json!({
            "grant_id": grant.id,
            "number_of_options": grant.number_of_options,
            "fair_value_per_option": grant.fair_value,
            "vesting_period": years,
            "exercise_price": grant.exercise_price,
            "total_compensation_cost": text(&cost, 2),
            "vesting_probability": chance,
        }));
    }
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "option_grants": lines,
        "total_compensation_cost": text(&total, 2),
        "equity_settled_expense": text(&in_shares, 2),
        "cash_settled_expense": text(&in_cash, 2),
        "dilutive_options": options,
        "dilutive_effect": text(&added.truncate(), 0),
        "recommendations": [
            "Ensure fair value calculations are documented",
            "Review vesting conditions",
            "Update option pricing model assumptions",
        ],
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Party {
    id: String,
    #[serde(default)]
    relationship: String,
    #[serde(default)]
    name: String,
}

#[derive(Debug, Clone, Deserialize)]
struct PartyDeal {
    #[serde(default)]
    related_party_id: String,
    amount: Money,
    #[serde(default)]
    nature: String,
    #[serde(default)]
    terms: String,
}

#[derive(Debug, Clone, Deserialize)]
struct PartiesRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    audit_id: String,
    identified_parties: Vec<Party>,
    transactions: Vec<PartyDeal>,
    #[serde(default)]
    management_compensation: Money,
    #[serde(default)]
    arms_length_comparison: bool,
}

/// Dealings with related parties.
///
/// - an amount of more than a million, either way, is significant;
/// - all dealings with subsidiaries and associates count as revenue, and those with managers, with their pay, as expenses;
/// - a dealing with somebody who is not in the list of parties is in `unidentified_transactions`, and one without its terms
///   is in `transactions_without_terms`. The disclosure is complete only without both.
///
/// Until 2026-12-26 a dealing with an unknown party was left out without a word, and the disclosure was always complete.
pub fn related_parties_from_json(payload: &Value) -> Result<Value, String> {
    let request: PartiesRequest = read(payload)?;
    let million = Money::from_i64(1_000_000);
    let of = |deal: &PartyDeal| {
        json!({
            "party": deal.related_party_id,
            "amount": text(&deal.amount, 2),
            "nature": deal.nature,
            "terms": deal.terms,
        })
    };
    let known = |deal: &&PartyDeal| {
        request
            .identified_parties
            .iter()
            .any(|party| party.id == deal.related_party_id)
    };
    let mut lines = Vec::new();
    let (mut revenue, mut expenses) = (Money::zero(), request.management_compensation.clone());
    for party in &request.identified_parties {
        let deals = request
            .transactions
            .iter()
            .filter(|deal| deal.related_party_id == party.id);
        let deals: Vec<&PartyDeal> = deals.collect();
        let total = Money::sum(deals.iter().map(|deal| &deal.amount));
        let mut natures: Vec<&str> = Vec::new();
        for deal in &deals {
            if !deal.nature.is_empty() && !natures.contains(&deal.nature.as_str()) {
                natures.push(&deal.nature);
            }
        }
        let relationship = party.relationship.to_lowercase();
        if relationship.contains("subsidiary") || relationship.contains("associate") {
            revenue = revenue.plus(&total);
        }
        if relationship.contains("management") {
            expenses = expenses.plus(&total);
        }
        lines.push(json!({
            "party_id": party.id,
            "relationship": party.relationship,
            "party_name": party.name,
            "transactions_count": deals.len(),
            "total_amount": text(&total, 2),
            "nature_of_transactions": natures,
        }));
    }
    let deals = &request.transactions;
    let mut significant: Vec<Value> = deals
        .iter()
        .filter(|deal| deal.amount.abs() > million)
        .map(of)
        .collect();
    if significant.is_empty() {
        significant.push(json!({ "message": "No individually significant transactions" }));
    }
    let strangers: Vec<Value> = deals.iter().filter(|deal| !known(deal)).map(of).collect();
    let silent: Vec<Value> = deals
        .iter()
        .filter(|deal| deal.terms.trim().is_empty())
        .map(of)
        .collect();
    let complete = strangers.is_empty() && silent.is_empty();
    Ok(json!({
        "company_id": request.company_id,
        "audit_id": request.audit_id,
        "related_parties": lines,
        "total_related_party_revenue": text(&revenue, 2),
        "total_related_party_expenses": text(&expenses, 2),
        "significant_transactions": significant,
        "unidentified_transactions": strangers,
        "transactions_without_terms": silent,
        "arms_length_conclusion": if request.arms_length_comparison {
            "Transfers at arm's length"
        } else {
            "Review of terms required"
        },
        "disclosure_completeness": if complete { "Complete" } else { "Incomplete" },
        "recommendations": [
            "Ensure all related party relationships are disclosed",
            "Document arm's length nature of transactions",
            "Review and approve related party transactions by independent directors",
        ],
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct LaterEvent {
    #[serde(default)]
    id: String,
    #[serde(default, alias = "settlement_date", alias = "date")]
    event_date: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    event_type: Option<String>,
    /// It shows how things already were when the year ended.
    #[serde(default, alias = "adjusting")]
    adjusting_event: bool,
    #[serde(alias = "amount")]
    financial_impact: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct LaterRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    audit_id: String,
    #[serde(default)]
    balance_sheet_date: String,
    #[serde(default)]
    authorization_date: String,
    #[serde(default)]
    events: Vec<LaterEvent>,
    #[serde(default)]
    litigation_updates: Vec<LaterEvent>,
    /// From what amount an event matters. 5,000,000 when it was not sent.
    #[serde(default)]
    materiality: Option<Money>,
}

/// What happened between the end of the year and the day the accounts were approved, by IAS 10. The end of a court case counts
/// like any other event.
///
/// Until 2026-12-26 court cases were listed and not counted, and the other events were counted and not listed.
pub fn later_events_from_json(payload: &Value) -> Result<Value, String> {
    let request: LaterRequest = read(payload)?;
    let matters = request
        .materiality
        .unwrap_or_else(|| Money::from_i64(5_000_000));
    let mut lines = Vec::new();
    let mut significant = Vec::new();
    let mut impact = Money::zero();
    let mut adjusting = 0;
    let cases = request.litigation_updates.iter().map(|case| (case, true));
    for (event, is_case) in request
        .events
        .iter()
        .map(|event| (event, false))
        .chain(cases)
    {
        let description = if is_case {
            format!("Litigation settlement: {}", event.description)
        } else {
            event.description.clone()
        };
        let kind = event.event_type.as_deref();
        lines.push(json!({
            "event_id": event.id,
            "event_date": event.event_date,
            "description": description,
            "event_type": kind.unwrap_or(if is_case { "legal" } else { "other" }),
            "adjusting": event.adjusting_event,
            "financial_impact": text(&event.financial_impact, 2),
        }));
        let size = event.financial_impact.abs();
        if event.adjusting_event {
            adjusting += 1;
            impact = impact.plus(&size);
        } else if size > matters {
            significant.push(description);
        }
    }
    if significant.is_empty() {
        significant.push("No significant non-adjusting events".to_string());
    }
    Ok(json!({
        "company_id": request.company_id,
        "audit_id": request.audit_id,
        "balance_sheet_date": request.balance_sheet_date,
        "authorization_date": request.authorization_date,
        "adjusting_events": adjusting,
        "non_adjusting_events": lines.len() - adjusting,
        "disclosure_required": !lines.is_empty(),
        "events_identified": lines,
        "total_adjusting_impact": text(&impact, 2),
        "significant_non_adjusting": significant,
        "recommendations": [
            "Adjust financial statements for adjusting events",
            "Disclose significant non-adjusting events in notes",
            "Update going concern assessment if applicable",
            "Review subsequent events up to report authorization date",
        ],
    }))
}

/// How often an amount comes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Frequency {
    Weekly,
    Monthly,
    Quarterly,
    Yearly,
}

impl Frequency {
    fn times_a_year(self) -> i64 {
        match self {
            Frequency::Weekly => 52,
            Frequency::Monthly => 12,
            Frequency::Quarterly => 4,
            Frequency::Yearly => 1,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Regular {
    amount: Money,
    #[serde(default)]
    category: String,
    /// Without it the amount is that of the whole period.
    #[serde(default)]
    frequency: Option<Frequency>,
}

#[derive(Debug, Clone, Deserialize)]
struct Owned {
    #[serde(alias = "amount")]
    value: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct HouseholdRequest {
    #[serde(default)]
    household_id: String,
    /// A month, `2026-10`, or a year, `2026`.
    #[serde(default)]
    period: String,
    #[serde(default)]
    incomes: Vec<Regular>,
    #[serde(default)]
    expenses: Vec<Regular>,
    #[serde(default)]
    assets: Vec<Owned>,
    #[serde(default)]
    liabilities: Vec<Owned>,
}

/// How many of such periods are in a year.
fn periods_a_year(period: &str) -> Result<i64, String> {
    let digits = |text: &str, count: usize| {
        text.len() == count && text.bytes().all(|byte| byte.is_ascii_digit())
    };
    let month = |text: &str| digits(text, 2) && ("01"..="12").contains(&text);
    match period.split_once('-') {
        Some((year, one)) if digits(year, 4) && month(one) => Ok(12),
        None if digits(period, 4) => Ok(1),
        _ => Err(format!(
            "period {period:?}: use a month such as 2026-10, or a year such as 2026"
        )),
    }
}

impl Regular {
    /// What it comes to in the period. A week is a 52nd part of a year, and a month a twelfth.
    fn in_the_period(&self, period: &str) -> Result<Money, String> {
        let Some(frequency) = self.frequency else {
            return Ok(self.amount.clone());
        };
        let yearly = self
            .amount
            .times(&Money::from_i64(frequency.times_a_year()));
        Ok(yearly.over(&Money::from_i64(periods_a_year(period)?)))
    }
}

/// The money of a household in a month or a year.
///
/// - every amount is counted for as often as it comes in the period;
/// - from 20% left over the budget is excellent, from 10% good, from nothing left fair, and below that poor;
/// - with no income there is no savings rate: the budget is poor when there are expenses, and `unknown` when there are none.
///
/// Until 2026-12-26 the frequency was not looked at, so the income of a year counted in each month, and an amount that could
/// not be read counted as nothing.
pub fn household_from_json(payload: &Value) -> Result<Value, String> {
    let request: HouseholdRequest = read(payload)?;
    let mut income = Money::zero();
    for one in &request.incomes {
        income = income.plus(&one.in_the_period(&request.period)?);
    }
    // in the order of their names, so that the same question has the same answer
    let mut categories: BTreeMap<&str, Money> = BTreeMap::new();
    for one in &request.expenses {
        let sum = categories.entry(&one.category).or_default();
        *sum = sum.plus(&one.in_the_period(&request.period)?);
    }
    let expenses = Money::sum(categories.values());
    let left = income.minus(&expenses);
    let saved = percent(&left, &income);
    let health = match &saved {
        None if expenses.is_zero() => "unknown",
        None => "poor",
        Some(saved) if *saved >= Money::from_i64(20) => "excellent",
        Some(saved) if *saved >= Money::from_i64(10) => "good",
        Some(saved) if !saved.is_negative() => "fair",
        Some(_) => "poor",
    };
    let categories: BTreeMap<&str, Value> = categories
        .iter()
        .map(|(name, sum)| (*name, text(sum, 2)))
        .collect();
    let owns = Money::sum(request.assets.iter().map(|one| &one.value));
    let owes = Money::sum(request.liabilities.iter().map(|one| &one.value));
    Ok(json!({
        "household_id": request.household_id,
        "period": request.period,
        "total_income": text(&income, 2),
        "total_expenses": text(&expenses, 2),
        "surplus_deficit": text(&left, 2),
        "savings_rate": text_or_null(saved.as_ref(), 1),
        "net_worth": text(&owns.minus(&owes), 2),
        "expense_by_category": categories,
        "budget_health": health,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_are_ranked_by_what_they_bring_for_their_cost() {
        let out = projects_from_json(&json!({
            "company_id": "C1", "discount_rate": "0.1",
            "projects": [
                { "id": "P2", "initial_investment": 500, "cash_flows": [100] },
                { "id": "P0", "initial_investment": 0, "cash_flows": [5] },
                { "id": "P1", "initial_investment": 1000, "cash_flows": [300, 400, 500] },
                { "id": "P3", "initial_investment": 100, "cash_flows": [0, 242] },
            ],
        }))
        .unwrap();
        let first = &out["project_analysis"][2];
        assert_eq!(first["pv_of_future_cash_flows"], "978.96");
        assert_eq!(first["profitability_index"], "0.9790");
        assert_eq!(first["npv"], "-21.04");
        assert_eq!(first["accept"], false);
        assert_eq!(out["total_investment_required"], "1600.00");
        let ranks: Vec<_> = (0..4)
            .map(|n| out["ranking_by_pi"][n]["project"].clone())
            .collect();
        assert_eq!(ranks, ["P3", "P1", "P2", "P0"]);
        assert_eq!(out["ranking_by_pi"][0]["pi"], "2.0000");
        assert_eq!(out["optimal_portfolio"], json!(["P3", "P0"]));
        let none = projects_from_json(&json!({ "discount_rate": 0, "projects": [] })).unwrap();
        assert_eq!(
            none["optimal_portfolio"],
            json!(["No projects meet acceptance criteria"])
        );
        assert!(projects_from_json(&json!({ "discount_rate": -1, "projects": [] })).is_err());
    }

    fn grants(years: i64) -> Result<Value, String> {
        share_options_from_json(&json!({
            "company_id": "C1", "period": "FY2026", "share_price": 60,
            "option_grants": [
                { "id": "G1", "number_of_options": 1000, "fair_value": 12, "vesting_period": years,
                  "vesting_probability": "0.9", "exercise_price": 50 },
                { "id": "G2", "number_of_options": 500, "fair_value": 8, "vesting_period": 2, "exercise_price": 40,
                  "cash_settled": true },
                { "id": "G3", "number_of_options": 10, "fair_value": 0, "vesting_period": 1, "exercise_price": 60 },
            ],
        }))
    }

    #[test]
    fn options_cost_their_worth_over_the_years_and_add_only_the_shares_not_bought_back() {
        let out = grants(3).unwrap();
        assert_eq!(out["total_compensation_cost"], "16000.00");
        assert_eq!(out["equity_settled_expense"], "3600.00");
        assert_eq!(out["cash_settled_expense"], "2000.00");
        assert_eq!(out["dilutive_options"], 1000);
        // 50,000 is paid in, which buys 833 of the 1,000 shares back at 60
        assert_eq!(out["dilutive_effect"], "166");
        assert_eq!(grants(0).unwrap()["equity_settled_expense"], "10800.00");
        assert!(grants(-1).unwrap_err().contains("G1"));
    }

    fn parties() -> Value {
        json!({
            "company_id": "C1", "audit_id": "A1", "management_compensation": 50000, "arms_length_comparison": true,
            "identified_parties": [
                { "id": "P1", "relationship": "Subsidiary", "name": "Sub Co" },
                { "id": "P2", "relationship": "Key management", "name": "Boss" },
            ],
            "transactions": [
                { "related_party_id": "P1", "amount": 1500000, "nature": "sales", "terms": "30d" },
                { "related_party_id": "P1", "amount": 200000, "nature": "sales", "terms": "30d" },
                { "related_party_id": "P2", "amount": 100000, "nature": "loan", "terms": "0%" },
            ],
        })
    }

    #[test]
    fn dealings_are_added_up_for_each_related_party() {
        let out = related_parties_from_json(&parties()).unwrap();
        let first = &out["related_parties"][0];
        assert_eq!(first["transactions_count"], 2);
        assert_eq!(first["total_amount"], "1700000.00");
        assert_eq!(first["nature_of_transactions"], json!(["sales"]));
        assert_eq!(out["total_related_party_revenue"], "1700000.00");
        assert_eq!(out["total_related_party_expenses"], "150000.00");
        assert_eq!(out["significant_transactions"].as_array().unwrap().len(), 1);
        assert_eq!(out["significant_transactions"][0]["amount"], "1500000.00");
        assert_eq!(out["disclosure_completeness"], "Complete");
    }

    #[test]
    fn an_unknown_party_makes_the_disclosure_incomplete() {
        let mut asked = parties();
        asked["transactions"][0]["related_party_id"] = json!("P9");
        asked["transactions"][1]["terms"] = json!("");
        let out = related_parties_from_json(&asked).unwrap();
        assert_eq!(out["unidentified_transactions"][0]["party"], "P9");
        assert_eq!(out["transactions_without_terms"][0]["amount"], "200000.00");
        assert_eq!(out["disclosure_completeness"], "Incomplete");
        // it is significant whoever it was with
        assert_eq!(out["significant_transactions"][0]["party"], "P9");
        let none = json!({ "identified_parties": [], "transactions": [] });
        let none = related_parties_from_json(&none).unwrap();
        let message = "No individually significant transactions";
        assert_eq!(
            none["significant_transactions"],
            json!([{ "message": message }])
        );
        assert_eq!(none["arms_length_conclusion"], "Review of terms required");
    }

    #[test]
    fn every_later_event_is_listed_and_counted() {
        let mut asked = json!({
            "company_id": "C1", "balance_sheet_date": "2026-06-30",
            "events": [
                { "id": "E1", "adjusting_event": true, "financial_impact": -250000, "description": "Customer insolvency" },
                { "id": "E2", "financial_impact": 8000000, "description": "Factory fire" },
                { "id": "E3", "financial_impact": 100000, "description": "Small claim" },
            ],
            "litigation_updates": [{ "id": "L1", "settlement_date": "2026-07-15", "description": "Patent suit",
                                     "adjusting": true, "amount": -300000 }],
        });
        let out = later_events_from_json(&asked).unwrap();
        assert_eq!(
            (&out["adjusting_events"], &out["non_adjusting_events"]),
            (&json!(2), &json!(2))
        );
        assert_eq!(out["total_adjusting_impact"], "550000.00");
        assert_eq!(out["significant_non_adjusting"], json!(["Factory fire"]));
        assert_eq!(out["events_identified"].as_array().unwrap().len(), 4);
        let case = &out["events_identified"][3];
        assert_eq!(case["event_type"], "legal");
        assert_eq!(case["event_date"], "2026-07-15");
        assert_eq!(case["financial_impact"], "-300000.00");
        asked["materiality"] = json!(50000);
        let out = later_events_from_json(&asked).unwrap();
        assert_eq!(
            out["significant_non_adjusting"],
            json!(["Factory fire", "Small claim"])
        );
        let quiet = later_events_from_json(&json!({})).unwrap();
        assert_eq!(quiet["disclosure_required"], false);
    }

    fn household(period: &str, incomes: Value, expenses: Value) -> Result<Value, String> {
        household_from_json(&json!({
            "household_id": "H1", "period": period, "incomes": incomes, "expenses": expenses,
            "assets": [{ "name": "cash", "value": 5000 }, { "name": "car", "value": 3000 }],
            "liabilities": [{ "name": "loan", "amount": 2000 }],
        }))
    }

    #[test]
    fn what_a_household_has_left() {
        let out = household(
            "2026-10",
            json!([{ "source": "salary", "amount": 2000 }, { "source": "rent", "amount": 500 }]),
            json!([
                { "category": "housing", "amount": 800 },
                { "category": "food", "amount": 400 },
                { "category": "housing", "amount": 200 },
            ]),
        )
        .unwrap();
        assert_eq!(out["total_income"], "2500.00");
        assert_eq!(out["surplus_deficit"], "1100.00");
        assert_eq!(out["savings_rate"], "44.0");
        assert_eq!(out["net_worth"], "6000.00");
        assert_eq!(
            out["expense_by_category"],
            json!({ "food": "400.00", "housing": "1000.00" })
        );
        assert_eq!(out["budget_health"], "excellent");
    }

    #[test]
    fn an_amount_counts_as_often_as_it_comes() {
        let incomes = json!([
            { "amount": 1200, "frequency": "yearly" },
            { "amount": 300, "frequency": "quarterly" },
            { "amount": 1000, "frequency": "monthly" },
        ]);
        let expenses = json!([{ "category": "food", "amount": 60, "frequency": "weekly" }]);
        let month = household("2026-10", incomes.clone(), expenses.clone()).unwrap();
        // 100 and 100 and 1,000
        assert_eq!(month["total_income"], "1200.00");
        assert_eq!(month["total_expenses"], "260.00");
        let year = household("2026", incomes.clone(), expenses).unwrap();
        assert_eq!(year["total_income"], "14400.00");
        assert_eq!(year["total_expenses"], "3120.00");
        for period in ["October", "2026-13", "2026-1", ""] {
            assert!(household(period, incomes.clone(), json!([]))
                .unwrap_err()
                .contains("period"));
        }
        let odd = json!([{ "amount": 1, "frequency": "daily" }]);
        assert!(household("2026", odd, json!([]))
            .unwrap_err()
            .contains("daily"));
    }

    #[test]
    fn without_income_there_is_no_savings_rate() {
        let idle = household("2026-10", json!([]), json!([])).unwrap();
        assert!(idle["savings_rate"].is_null());
        assert_eq!(idle["budget_health"], "unknown");
        let spends = json!([{ "category": "food", "amount": 5 }]);
        assert_eq!(
            household("2026-10", json!([]), spends).unwrap()["budget_health"],
            "poor"
        );
    }

    #[test]
    fn every_digit_of_a_large_figure_is_kept() {
        let incomes = json!([{ "amount": "123456789012345678901234567890.123456" }, { "amount": "0.876544" }]);
        let expenses =
            json!([{ "category": "housing", "amount": "123456789012345678901234567889.000000" }]);
        let out = household("2026-11", incomes, expenses).unwrap();
        assert_eq!(out["surplus_deficit"], "2.00");
        assert_eq!(out["total_income"], "123456789012345678901234567891.00");
        assert_eq!(out["budget_health"], "fair");
    }

    #[test]
    fn an_amount_that_cannot_be_read_is_refused() {
        let incomes = json!([{ "source": "salary", "amount": "twelve" }, { "source": "rent", "amount": 100 }]);
        assert!(household("2026-11", incomes, json!([])).is_err());
    }
}
