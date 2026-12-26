//! IFRS 15: when the price of a contract with a customer becomes revenue.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    above_zero, as_sent, from_zero_to, not_below_zero, percent, read, text, text_or_null,
};
use vimbai_common::Money;
use vimbai_market_risk::growth;

fn whole(number: i64) -> Money {
    Money::from_i64(number)
}

/// Of a hundred.
fn part_of(amount: &Money, percentage: &Money) -> Money {
    amount.times(percentage).over(&whole(100))
}

#[derive(Debug, Clone, Deserialize)]
struct Contract {
    contract_id: String,
    performance_obligation_ids: Vec<String>,
    transaction_price: Money,
    /// What is added to the price, after the caution of `variable-consideration`.
    #[serde(default)]
    variable_consideration: Money,
    #[serde(default)]
    non_cash_consideration: Money,
    /// What the seller pays the customer. It lowers the price.
    #[serde(default)]
    consideration_payable_customer: Money,
    #[serde(default)]
    significant_financing_component: bool,
    /// The interest that is in the price because it is paid long after, or before, the delivery.
    #[serde(default)]
    financing_component: Option<Money>,
    /// From 0 to 1.
    #[serde(default)]
    probability_of_collection: Option<Money>,
    #[serde(default)]
    enforceable: Option<bool>,
    #[serde(default)]
    has_commercial_substance: Option<bool>,
    #[serde(default)]
    approved_by_both: Option<bool>,
    /// What the customer was billed so far.
    #[serde(default)]
    billed: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct Obligation {
    obligation_id: String,
    #[serde(default)]
    description: String,
    /// `point_in_time` or `over_time`.
    obligation_type: String,
    standalone_selling_price: Money,
    #[serde(default)]
    satisfied: bool,
}

impl Contract {
    /// Why it is not a contract yet, and what was not said about it.
    fn doubts(&self) -> (Vec<&'static str>, Vec<&'static str>) {
        let half = whole(1).over(&whole(2));
        let collected = self.probability_of_collection.as_ref();
        let collected = collected.map(|chance| *chance > half);
        let mut against = Vec::new();
        let mut unsaid = Vec::new();
        for (name, answer, reason) in [
            (
                "probability_of_collection",
                collected,
                "it is not likely that the customer pays",
            ),
            ("enforceable", self.enforceable, "it cannot be enforced"),
            (
                "has_commercial_substance",
                self.has_commercial_substance,
                "it has no commercial substance",
            ),
            (
                "approved_by_both",
                self.approved_by_both,
                "it was not approved by both",
            ),
        ] {
            match answer {
                Some(true) => {}
                Some(false) => against.push(reason),
                None => unsaid.push(name),
            }
        }
        (against, unsaid)
    }

    fn price(&self) -> Result<Money, String> {
        let interest = match &self.financing_component {
            Some(interest) => interest.clone(),
            None if self.significant_financing_component => {
                return Err("financing_component is needed: the interest in the price".to_string())
            }
            None => Money::zero(),
        };
        Ok(self
            .transaction_price
            .plus(&self.variable_consideration)
            .plus(&self.non_cash_consideration)
            .minus(&self.consideration_payable_customer)
            .minus(&interest))
    }
}

/// The five steps: is it a contract, what was promised, what is the price, how is it shared out, and how much is earned.
///
/// The price is shared by what each promise would cost alone, to the last cent. A promise kept over time is earned as it
/// advances; any other when it is kept.
///
/// Until 2026-12-26 every contract had a chance of 0.95 to be paid, only the fixed price was shared, a promise that was not
/// in the request was left out, and what is owed to customers was counted again for every contract.
pub fn recognize_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        company_id: String,
        reporting_date: String,
        contracts: Vec<Contract>,
        performance_obligations: Vec<Obligation>,
        /// How far each promise is, from 0 to 1.
        #[serde(default)]
        actual_progress: Vec<(String, Money)>,
    }
    let request: Request = read(payload)?;
    for (id, progress) in &request.actual_progress {
        from_zero_to(progress, 1, &format!("the progress of {id}"))?;
    }
    let one = whole(1);
    let (mut step1, mut step2, mut step3, mut step4) = (vec![], vec![], vec![], vec![]);
    let mut positions = Vec::new();
    let (mut total_earned, mut total_left) = (Money::zero(), Money::zero());
    let mut total_owed = Some(Money::zero());

    for contract in &request.contracts {
        let id = &contract.contract_id;
        let named = |problem: String| format!("contract {id}: {problem}");
        if let Some(chance) = &contract.probability_of_collection {
            from_zero_to(chance, 1, "probability_of_collection").map_err(named)?;
        }
        let (against, unsaid) = contract.doubts();
        let approved = against.is_empty();
        step1.push(json!({
            "contract_id": id,
            "contract_exists": approved,
            "probability_of_collection": contract.probability_of_collection,
            "enforceability": contract.enforceable,
            "has_commercial_substance": contract.has_commercial_substance,
            "approved": approved,
            "reasons_for_rejection": against,
            "not_said": unsaid,
        }));

        let mut promised = Vec::new();
        for wanted in &contract.performance_obligation_ids {
            let all = &request.performance_obligations;
            let found = all.iter().find(|one| one.obligation_id == *wanted);
            promised.push(
                found
                    .ok_or_else(|| named(format!("{wanted} is not in performance_obligations")))?,
            );
        }
        let mut weights = Vec::new();
        for one in &promised {
            let name = format!("the standalone_selling_price of {}", one.obligation_id);
            not_below_zero(&one.standalone_selling_price, &name).map_err(named)?;
            weights.push(one.standalone_selling_price.clone());
        }
        above_zero(
            &Money::sum(weights.iter()),
            "the standalone selling price of what was promised",
        )
        .map_err(named)?;
        let price = contract.price().map_err(named)?;
        not_below_zero(&price, "the whole price").map_err(named)?;
        let parts = price.allocate(&weights, 2);
        let variable = contract.variable_consideration.allocate(&weights, 2);

        let mut earned = Money::zero();
        let mut unfinished = Vec::new();
        for (promise, part) in promised.iter().zip(&parts) {
            let sent = request
                .actual_progress
                .iter()
                .find(|(id, _)| *id == promise.obligation_id);
            let progress = match sent {
                _ if promise.satisfied => one.clone(),
                Some((_, progress)) => progress.clone(),
                None => Money::zero(),
            };
            let over_time = match promise.obligation_type.as_str() {
                "over_time" => true,
                "point_in_time" => false,
                other => {
                    let words = "use point_in_time or over_time";
                    return Err(named(format!("obligation_type {other:?}: {words}")));
                }
            };
            let done = progress == one;
            let revenue = if !approved {
                Money::zero()
            } else if over_time {
                part.times(&progress).round(2)
            } else if done {
                part.clone()
            } else {
                Money::zero()
            };
            if !done {
                unfinished.push(&promise.obligation_id);
            }
            earned = earned.plus(&revenue);
            step4.push(json!({
                "obligation_id": promise.obligation_id,
                "method": promise.obligation_type,
                "progress_percentage": text(&progress.times(&whole(100)), 2),
                "satisfied_over_time": over_time,
                "satisfied": done,
                "revenue_to_recognize": text(&revenue, 2),
            }));
        }
        let shared: Vec<Value> = promised
            .iter()
            .zip(&parts)
            .map(|(promise, part)| json!([promise.obligation_id, text(part, 2)]))
            .collect();
        let shared_variable: Vec<Value> = promised
            .iter()
            .zip(&variable)
            .map(|(promise, part)| json!([promise.obligation_id, text(part, 2)]))
            .collect();
        step2.push(json!({
            "contract_id": id,
            "distinct_goods_or_services":
                promised.iter().map(|one| &one.description).collect::<Vec<_>>(),
            "performance_obligations_identified": promised.len(),
        }));
        step3.push(json!({
            "contract_id": id,
            "transaction_price": text(&contract.transaction_price, 2),
            "price_to_allocate": text(&price, 2),
            "allocations": shared,
            "variable_consideration_allocated": shared_variable,
            "remaining_obligations": unfinished,
        }));

        let net = contract.billed.as_ref().map(|billed| earned.minus(billed));
        let asset = net.as_ref().map(Money::max_zero);
        let owed = net.as_ref().map(|net| net.negate().max_zero());
        positions.push(json!({
            "contract_id": id,
            "contract_asset": text_or_null(asset.as_ref(), 2),
            "contract_liability": text_or_null(owed.as_ref(), 2),
            "net_position": text_or_null(net.as_ref(), 2),
        }));
        total_owed = total_owed.zip(owed).map(|(all, one)| all.plus(&one));
        total_left = total_left.plus(&price.minus(&earned));
        total_earned = total_earned.plus(&earned);
    }
    Ok(json!({
        "company_id": request.company_id,
        "reporting_date": request.reporting_date,
        "step1_analysis": step1,
        "step2_obligations": step2,
        "step3_allocations": step3,
        "step4_satisfaction": step4,
        "contract_assets": positions,
        "total_revenue_recognized": text(&total_earned, 2),
        "total_contract_liabilities": text_or_null(total_owed.as_ref(), 2),
        "remaining_performance_obligations": text(&total_left, 2),
    }))
}

/// The part of a price that is not certain, such as a bonus.
///
/// With two outcomes, as for a bonus, a milestone or a penalty, the most likely one is taken; with many, the average.
/// `method` can say which. `constraint_applied` is the part, from 0 to 1, that is not likely to be taken back later.
///
/// Until 2026-12-26 it was the other way round for sales.
pub fn variable_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        contract_id: String,
        variable_type: String,
        expected_value: Money,
        most_likely_amount: Money,
        constraint_applied: Money,
        #[serde(default)]
        method: Option<String>,
    }
    let request: Request = read(payload)?;
    from_zero_to(&request.constraint_applied, 1, "constraint_applied")?;
    let two_outcomes = match (request.method.as_deref(), request.variable_type.as_str()) {
        (Some("most_likely_amount"), _) => true,
        (Some("expected_value"), _) => false,
        (Some(other), _) => {
            let words = "use expected_value or most_likely_amount";
            return Err(format!("method {other:?}: {words}"));
        }
        (None, kind) => matches!(
            kind,
            "bonus" | "performance_bonus" | "milestone" | "penalty"
        ),
    };
    let (method, estimate) = if two_outcomes {
        ("most likely amount", &request.most_likely_amount)
    } else {
        ("expected value", &request.expected_value)
    };
    let kept = estimate.times(&request.constraint_applied);
    Ok(json!({
        "contract_id": request.contract_id,
        "variable_type": request.variable_type,
        "expected_value": as_sent(&request.expected_value),
        "most_likely_amount": as_sent(&request.most_likely_amount),
        "method_used": method,
        "pre_constraint": text(estimate, 2),
        "constraint_applied": request.constraint_applied,
        "constrained_estimate": text(&kept, 2),
        "reversal_risk": if kept == *estimate { "low" } else { "constrained" },
    }))
}

/// What a promise would cost alone, and its part of the price.
///
/// A price that can be seen comes first, then what the market would pay, then the cost and a margin. Until 2026-12-26 the
/// market came first even when there was a price to see.
pub fn standalone_price_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        obligation_id: String,
        #[serde(default)]
        observable_price: Option<Money>,
        #[serde(default)]
        adjusted_market_assessment: Option<Money>,
        #[serde(default)]
        expected_cost_plus_margin: Option<Money>,
        #[serde(default)]
        allocation_percentage: Option<Money>,
        /// Of everything promised in the contract. It gives the percentage when none was sent.
        #[serde(default)]
        total_standalone_selling_prices: Option<Money>,
        transaction_price: Money,
    }
    let request: Request = read(payload)?;
    let sent = [
        ("observable price", &request.observable_price),
        (
            "adjusted market assessment",
            &request.adjusted_market_assessment,
        ),
        (
            "expected cost plus margin",
            &request.expected_cost_plus_margin,
        ),
    ];
    let above = |price: &Option<Money>| price.clone().filter(|price| *price > Money::zero());
    let (method, price) = sent
        .into_iter()
        .find_map(|(method, price)| above(price).map(|price| (method, price)))
        .ok_or(
            "observable_price, adjusted_market_assessment or expected_cost_plus_margin is needed",
        )?;
    let share = match (
        &request.allocation_percentage,
        &request.total_standalone_selling_prices,
    ) {
        (Some(share), _) => Some(share.clone()),
        (None, Some(total)) => percent(&price, total),
        (None, None) => None,
    };
    if let Some(share) = &share {
        from_zero_to(share, 100, "allocation_percentage")?;
    }
    let part = share
        .as_ref()
        .map(|share| part_of(&request.transaction_price, share));
    let as_sent = |amount: &Option<Money>| amount.as_ref().map(as_sent);
    Ok(json!({
        "obligation_id": request.obligation_id,
        "observable_price": as_sent(&request.observable_price),
        "adjusted_market_assessment": as_sent(&request.adjusted_market_assessment),
        "expected_cost_plus_margin": as_sent(&request.expected_cost_plus_margin),
        "recommended_ssp": text(&price, 2),
        "method_used": method,
        "allocation_percentage": text_or_null(share.as_ref(), 4),
        "allocated_transaction_price": text_or_null(part.as_ref(), 2),
    }))
}

/// How far a promise is: by what was delivered, or by what was put in.
///
/// What was put in is measured by its cost, or by the hours or materials when no costs were sent. `allocated_price`, the
/// part of the price for this promise, gives the revenue and the profit.
///
/// Until 2026-12-26 a delivery was half done unless the name of the promise had "units" in it, and the parts of the costs
/// and of the hours were averaged.
pub fn progress_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        obligation_id: String,
        method: String,
        #[serde(default)]
        units_delivered: Option<Money>,
        #[serde(default)]
        total_units: Money,
        #[serde(default)]
        costs_incurred: Money,
        #[serde(default)]
        total_estimated_costs: Money,
        #[serde(default)]
        resources_consumed: Option<Money>,
        #[serde(default)]
        total_resources: Money,
        #[serde(default)]
        allocated_price: Option<Money>,
    }
    let request: Request = read(payload)?;
    let zero = Money::zero();
    let costs = &request.total_estimated_costs;
    let (name, done, of) = match request.method.as_str() {
        "output_methods" => {
            above_zero(&request.total_units, "total_units")?;
            let units = request.units_delivered.as_ref();
            let units = units.ok_or("units_delivered is needed")?;
            ("units", units, &request.total_units)
        }
        "input_methods" if *costs > zero => ("costs", &request.costs_incurred, costs),
        "input_methods" => {
            let name = "total_estimated_costs or total_resources";
            above_zero(&request.total_resources, name)?;
            let used = request.resources_consumed.as_ref();
            let used = used.ok_or("resources_consumed is needed")?;
            ("resources", used, &request.total_resources)
        }
        other => {
            let words = "use output_methods or input_methods";
            return Err(format!("method {other:?}: {words}"));
        }
    };
    not_below_zero(done, name)?;
    // more than was planned is still only the whole promise
    let done = if done > of { of } else { done };
    let price = request.allocated_price.as_ref();
    let revenue = price.map(|price| price.times(done).over(of));
    let profit = price
        .filter(|_| *costs > zero)
        .map(|price| price.minus(costs));
    Ok(json!({
        "obligation_id": request.obligation_id,
        "method_used": request.method,
        "measured_by": name,
        "progress_percentage": text_or_null(percent(done, of).as_ref(), 2),
        "revenue_to_recognize": text_or_null(revenue.as_ref(), 2),
        "costs_incurred": text(&request.costs_incurred, 2),
        "estimated_total_costs": text(costs, 2),
        "expected_profit": text_or_null(profit.as_ref(), 2),
    }))
}

/// A right to buy more later at a better price. It is a promise of its own when the customer would not have it otherwise.
///
/// `discount_rate` is for a year and needs `years_to_exercise`; `expected_exercise` is a percentage. Until 2026-12-26 the
/// rate was taken off once, whatever the time.
pub fn option_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        option_type: String,
        has_material_right: bool,
        #[serde(default)]
        standalone_selling_price: Option<Money>,
        #[serde(default)]
        discount_rate: Money,
        #[serde(default)]
        years_to_exercise: Option<Money>,
        #[serde(default)]
        expected_exercise: Option<Money>,
    }
    let request: Request = read(payload)?;
    if !request.has_material_right {
        return Ok(json!({
            "option_type": request.option_type,
            "has_material_right": false,
            "is_performance_obligation": false,
            "standalone_selling_price": null,
            "present_value": null,
            "probability_adjusted_value": null,
            "treatment": "not a distinct good/service - no separate recognition",
        }));
    }
    let price = request
        .standalone_selling_price
        .as_ref()
        .ok_or("standalone_selling_price is needed")?;
    let likely = request
        .expected_exercise
        .as_ref()
        .ok_or("expected_exercise is needed")?;
    from_zero_to(likely, 100, "expected_exercise")?;
    not_below_zero(&request.discount_rate, "discount_rate")?;
    let today = if request.discount_rate.is_zero() {
        price.clone()
    } else {
        let years = request.years_to_exercise.as_ref();
        let years = years.ok_or("years_to_exercise is needed to discount")?;
        not_below_zero(years, "years_to_exercise")?;
        let places = 34;
        let power = growth::logarithm(&whole(1).plus(&request.discount_rate), places)?;
        let grown = growth::e_to(&power.times(years), places)?;
        price.over(&grown)
    };
    Ok(json!({
        "option_type": request.option_type,
        "has_material_right": true,
        "is_performance_obligation": true,
        "standalone_selling_price": as_sent(price),
        "present_value": text(&today, 2),
        "probability_adjusted_value": text(&part_of(&today, likely), 2),
        "treatment": "allocated to transaction price as material right",
    }))
}

/// What changing a contract does to the revenue, now and later. `original_progress` is from 0 to 1.
///
/// - New goods at their own price are a contract of their own (`new_goods`, `priced_at_standalone`).
/// - When what is left can stand alone (`remaining_goods_distinct`), the change is earned with the rest.
/// - Otherwise it is one promise, and the part that is done is corrected now.
///
/// Until 2026-12-26 a new price was earned now for the part that was not done, and new goods were earned at once.
pub fn modification_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        original_contract_id: String,
        modification_type: String,
        original_price: Money,
        new_price: Money,
        original_progress: Money,
        #[serde(default)]
        priced_at_standalone: bool,
        #[serde(default)]
        remaining_goods_distinct: Option<bool>,
        #[serde(default)]
        modification_date: String,
    }
    let request: Request = read(payload)?;
    from_zero_to(&request.original_progress, 1, "original_progress")?;
    let new_goods = match request.modification_type.as_str() {
        "new_goods" => true,
        "price_change" | "scope_change" => false,
        other => {
            let words = "use new_goods, price_change or scope_change";
            return Err(format!("modification_type {other:?}: {words}"));
        }
    };
    let change = request.new_price.minus(&request.original_price);
    let (now, treatment) = if new_goods && request.priced_at_standalone {
        (Money::zero(), "separate contract")
    } else {
        match request.remaining_goods_distinct {
            Some(true) => (Money::zero(), "prospective - earned with what is left"),
            Some(false) => (
                change.times(&request.original_progress).round(2),
                "cumulative catch-up - the part that is done is corrected now",
            ),
            None => {
                return Err(
                    "remaining_goods_distinct is needed: can what is left stand alone?".to_string(),
                )
            }
        }
    };
    Ok(json!({
        "original_contract_id": request.original_contract_id,
        "modification_type": request.modification_type,
        "original_price": as_sent(&request.original_price),
        "new_price": as_sent(&request.new_price),
        "price_change": text(&change, 2),
        "additional_revenue": text(&now, 2),
        "later_revenue": text(&change.minus(&now), 2),
        "treatment": treatment,
        "modification_date": request.modification_date,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contract(id: &str) -> Value {
        json!({"contract_id": id, "customer_id": "cust-1", "transaction_price": "100000",
               "performance_obligation_ids": ["po1", "po2"]})
    }

    fn recognize(contracts: Vec<Value>, progress: Value) -> Result<Value, String> {
        recognize_from_json(&json!({
            "company_id": "c-1", "reporting_date": "2026-12-31", "contracts": contracts,
            "performance_obligations": [
                {"obligation_id": "po1", "description": "Licence",
                 "obligation_type": "point_in_time", "standalone_selling_price": "60000"},
                {"obligation_id": "po2", "description": "Installation",
                 "obligation_type": "over_time", "standalone_selling_price": "40000"}],
            "actual_progress": progress}))
    }

    #[test]
    fn a_price_is_shared_and_earned_as_the_promises_are_kept() {
        let mut one = contract("K1");
        one["billed"] = json!("80000");
        let out = recognize(vec![one], json!([["po1", "1"], ["po2", "0.4"]])).unwrap();
        let parts = json!([["po1", "60000.00"], ["po2", "40000.00"]]);
        assert_eq!(out["step3_allocations"][0]["allocations"], parts);
        let left = json!(["po2"]);
        assert_eq!(out["step3_allocations"][0]["remaining_obligations"], left);
        assert_eq!(out["step4_satisfaction"][1]["progress_percentage"], "40.00");
        assert_eq!(out["total_revenue_recognized"], "76000.00");
        assert_eq!(out["remaining_performance_obligations"], "24000.00");
        assert_eq!(out["contract_assets"][0]["contract_liability"], "4000.00");
        assert_eq!(out["total_contract_liabilities"], "4000.00");
    }

    #[test]
    fn a_promise_kept_at_once_is_not_earned_before() {
        let out = recognize(vec![contract("K1")], json!([["po1", "0.9"]])).unwrap();
        assert_eq!(out["total_revenue_recognized"], "0.00");
        assert_eq!(out["contract_assets"][0]["net_position"], Value::Null);
        assert_eq!(out["total_contract_liabilities"], Value::Null);
    }

    #[test]
    fn two_contracts_are_each_counted_once() {
        let billed = |id: &str| {
            let mut one = contract(id);
            one["billed"] = json!("50000");
            one
        };
        let out = recognize(vec![billed("K1"), billed("K2")], json!([])).unwrap();
        assert_eq!(out["total_contract_liabilities"], "100000.00");
        assert_eq!(out["remaining_performance_obligations"], "200000.00");
    }

    #[test]
    fn the_whole_price_is_shared() {
        let mut one = contract("K1");
        one["variable_consideration"] = json!("10000");
        one["non_cash_consideration"] = json!("5000");
        one["consideration_payable_customer"] = json!("3000");
        one["significant_financing_component"] = json!(true);
        let error = recognize(vec![one.clone()], json!([])).unwrap_err();
        assert!(error.contains("financing_component"), "{error}");
        one["financing_component"] = json!("2000");
        let out = recognize(vec![one], json!([])).unwrap();
        let step = &out["step3_allocations"][0];
        assert_eq!(step["price_to_allocate"], "110000.00");
        assert_eq!(step["allocations"][0][1], "66000.00");
        assert_eq!(step["variable_consideration_allocated"][1][1], "4000.00");
    }

    #[test]
    fn a_customer_who_will_not_pay_brings_no_revenue() {
        let mut one = contract("K1");
        one["probability_of_collection"] = json!("0.3");
        let out = recognize(vec![one], json!([["po1", "1"]])).unwrap();
        assert_eq!(out["step1_analysis"][0]["approved"], false);
        assert_eq!(out["total_revenue_recognized"], "0.00");
        let out = recognize(vec![contract("K1")], json!([["po1", "1"]])).unwrap();
        let step = &out["step1_analysis"][0];
        assert_eq!(step["probability_of_collection"], Value::Null);
        assert_eq!(step["not_said"].as_array().unwrap().len(), 4);
        assert_eq!(out["total_revenue_recognized"], "60000.00");
    }

    #[test]
    fn what_cannot_be_right_is_refused_by_name() {
        let error = recognize(vec![contract("K1")], json!([["po2", "1.5"]])).unwrap_err();
        assert!(error.contains("po2"), "{error}");
        let mut one = contract("K1");
        one["performance_obligation_ids"] = json!(["po1", "po9"]);
        let error = recognize(vec![one], json!([])).unwrap_err();
        assert!(error.contains("po9"), "{error}");
        let mut one = contract("K1");
        one["transaction_price"] = json!("many");
        assert!(recognize(vec![one], json!([])).is_err());
    }

    #[test]
    fn a_large_price_is_shared_to_the_last_cent() {
        let mut one = contract("K1");
        one["transaction_price"] = json!("123456789012345678901.55");
        let out = recognize(vec![one], json!([])).unwrap();
        let parts = json!([
            ["po1", "74074073407407407340.93"],
            ["po2", "49382715604938271560.62"]
        ]);
        assert_eq!(out["step3_allocations"][0]["allocations"], parts);
    }

    #[test]
    fn two_outcomes_take_the_likely_one_and_many_the_average() {
        let asked = |kind: &str, constraint: &str| {
            variable_from_json(&json!({"contract_id": "K1", "variable_type": kind,
                "expected_value": "90000", "most_likely_amount": "80000",
                "constraint_applied": constraint}))
        };
        let bonus = asked("bonus", "0.8").unwrap();
        assert_eq!(bonus["method_used"], "most likely amount");
        assert_eq!(bonus["constrained_estimate"], "64000.00");
        assert_eq!(bonus["reversal_risk"], "constrained");
        let sales = asked("sales_based", "1").unwrap();
        assert_eq!(sales["pre_constraint"], "90000.00");
        assert_eq!(sales["reversal_risk"], "low");
        assert!(asked("bonus", "1.5").is_err());
    }

    #[test]
    fn a_price_that_can_be_seen_comes_first() {
        let mut asked = json!({"obligation_id": "po1", "observable_price": "55000",
            "adjusted_market_assessment": "60000", "expected_cost_plus_margin": "48000",
            "total_standalone_selling_prices": "110000", "transaction_price": "100000"});
        let out = standalone_price_from_json(&asked).unwrap();
        assert_eq!(out["recommended_ssp"], "55000.00");
        assert_eq!(out["allocation_percentage"], "50.0000");
        assert_eq!(out["allocated_transaction_price"], "50000.00");
        asked["observable_price"] = Value::Null;
        asked["allocation_percentage"] = json!("60");
        let out = standalone_price_from_json(&asked).unwrap();
        assert_eq!(out["method_used"], "adjusted market assessment");
        assert_eq!(out["allocated_transaction_price"], "60000.00");
    }

    #[test]
    fn a_delivery_is_measured_by_what_was_delivered() {
        let mut asked = json!({"obligation_id": "road", "method": "output_methods",
            "units_delivered": "30", "total_units": "120", "allocated_price": "1000"});
        let out = progress_from_json(&asked).unwrap();
        assert_eq!(out["progress_percentage"], "25.00");
        assert_eq!(out["revenue_to_recognize"], "250.00");
        asked["units_delivered"] = json!("150");
        let out = progress_from_json(&asked).unwrap();
        assert_eq!(out["progress_percentage"], "100.00");
        asked["total_units"] = json!("0");
        assert!(progress_from_json(&asked)
            .unwrap_err()
            .contains("total_units"));
    }

    #[test]
    fn work_is_measured_by_its_cost_or_else_by_its_hours() {
        let mut asked = json!({"obligation_id": "road", "method": "input_methods",
            "costs_incurred": "500", "total_estimated_costs": "1000", "resources_consumed": "20",
            "total_resources": "100", "allocated_price": "900"});
        let out = progress_from_json(&asked).unwrap();
        assert_eq!(out["measured_by"], "costs");
        assert_eq!(out["progress_percentage"], "50.00");
        assert_eq!(out["expected_profit"], "-100.00");
        asked["total_estimated_costs"] = json!("0");
        let out = progress_from_json(&asked).unwrap();
        assert_eq!(out["progress_percentage"], "20.00");
        assert_eq!(out["expected_profit"], Value::Null);
        asked["method"] = json!("guess");
        assert!(progress_from_json(&asked).is_err());
    }

    #[test]
    fn a_right_to_buy_later_is_worth_less_today() {
        let mut asked = json!({"option_type": "future_purchase", "has_material_right": true,
            "standalone_selling_price": "1210", "discount_rate": "0.1", "expected_exercise": "60"});
        assert!(option_from_json(&asked).unwrap_err().contains("years"));
        asked["years_to_exercise"] = json!("2");
        let out = option_from_json(&asked).unwrap();
        assert_eq!(out["present_value"], "1000.00");
        assert_eq!(out["probability_adjusted_value"], "600.00");
        asked["has_material_right"] = json!(false);
        let out = option_from_json(&asked).unwrap();
        assert_eq!(out["is_performance_obligation"], false);
    }

    #[test]
    fn a_change_is_earned_now_later_or_in_its_own_contract() {
        let mut asked = json!({"original_contract_id": "K1", "modification_type": "price_change",
            "original_price": "100000", "new_price": "120000", "original_progress": "0.4"});
        assert!(modification_from_json(&asked).is_err());
        asked["remaining_goods_distinct"] = json!(false);
        let out = modification_from_json(&asked).unwrap();
        assert_eq!(out["additional_revenue"], "8000.00");
        assert_eq!(out["later_revenue"], "12000.00");
        asked["remaining_goods_distinct"] = json!(true);
        let out = modification_from_json(&asked).unwrap();
        assert_eq!(out["additional_revenue"], "0.00");
        asked["modification_type"] = json!("new_goods");
        asked["priced_at_standalone"] = json!(true);
        let out = modification_from_json(&asked).unwrap();
        assert_eq!(out["treatment"], "separate contract");
    }
}
