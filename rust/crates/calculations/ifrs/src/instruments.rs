//! IFRS 9: how a financial asset is measured, what is expected to be lost on it, and whether a hedge works.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::dates::years_through;
use vimbai_common::figures::{
    above_zero, as_sent, from_zero_to, not_below_zero, ratio, read, text, text_or_null,
};
use vimbai_common::Money;
use vimbai_market_risk::growth;

const PLACES: u16 = 34;

fn one() -> Money {
    Money::from_i64(1)
}

fn at_most_one(part: Money) -> Money {
    if part > one() {
        one()
    } else {
        part
    }
}

/// `base` times itself so many years, which can be a part of one.
fn over_years(base: &Money, years: &Money) -> Result<Money, String> {
    let power = growth::logarithm(base, PLACES)?.times(years);
    growth::e_to(&power, PLACES)
}

/// The chance to fail in any of the years, when the chance is the same in each.
fn over_a_life(yearly: &Money, years: &Money) -> Result<Money, String> {
    let survives = one().minus(yearly);
    if survives.is_zero() {
        return Ok(one());
    }
    Ok(one().minus(&over_years(&survives, years)?))
}

#[derive(Debug, Clone, Deserialize)]
struct Asset {
    asset_id: String,
    /// `debt`, `equity` or `derivative`.
    asset_type: String,
    /// `amortized_cost`, `FVOCI` or `FVTPL`: how it is measured now.
    category: String,
    /// Before any loss is taken off.
    carrying_amount: Money,
    #[serde(default)]
    fair_value: Option<Money>,
    #[serde(default)]
    effective_interest_rate: Money,
    #[serde(default)]
    maturity_date: Option<String>,
    /// Only the principal and interest on it are paid. A debt is taken to be so unless it was said not to be.
    #[serde(default)]
    sppi_passed: Option<bool>,
    /// 1, 2 or 3.
    #[serde(default)]
    expected_credit_loss_stage: Option<u8>,
    /// Within a year. Without it, the one of the request is used; the same for the next.
    #[serde(default)]
    probability_of_default: Option<Money>,
    #[serde(default)]
    loss_given_default: Option<Money>,
    #[serde(default)]
    lifetime_pd: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct Holding {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    reporting_date: String,
    #[serde(default)]
    financial_assets: Vec<Asset>,
    /// Each multiplies the chance of a loss, such as 1.2 in a bad year. Used with `include_macroeconomic`.
    #[serde(default)]
    forward_looking_factors: Vec<(String, Money)>,
    #[serde(default)]
    include_macroeconomic: bool,
    #[serde(default)]
    base_pdg: Option<Money>,
    #[serde(default)]
    base_lgd: Option<Money>,
}

struct Loss {
    chance: Money,
    lifetime: Option<Money>,
    given: Money,
    expected: Money,
}

impl Holding {
    fn outlook(&self) -> Result<Money, String> {
        let mut outlook = one();
        if self.include_macroeconomic {
            for (name, factor) in &self.forward_looking_factors {
                not_below_zero(factor, name)?;
                outlook = outlook.times(factor);
            }
        }
        Ok(outlook)
    }

    /// In the first stage the loss of the next year is expected, in the second that of the whole life, and in the third
    /// it has happened.
    fn loss(&self, asset: &Asset, outlook: &Money) -> Result<Loss, String> {
        let known = |own: &Option<Money>, all: &Option<Money>, name: &str| {
            let found = own.clone().or_else(|| all.clone());
            let found = found.ok_or_else(|| format!("{name} is needed"))?;
            from_zero_to(&found, 1, name)?;
            Ok::<Money, String>(found)
        };
        let stage = asset
            .expected_credit_loss_stage
            .ok_or("expected_credit_loss_stage is needed")?;
        let given = known(
            &asset.loss_given_default,
            &self.base_lgd,
            "loss_given_default",
        )?;
        let yearly = || {
            let name = "probability_of_default";
            let yearly = known(&asset.probability_of_default, &self.base_pdg, name)?;
            Ok::<Money, String>(at_most_one(yearly.times(outlook)))
        };
        let lifetime = |yearly: &Money| match (&asset.lifetime_pd, &asset.maturity_date) {
            (Some(chance), _) => {
                from_zero_to(chance, 1, "lifetime_pd")?;
                Ok(Some(at_most_one(chance.times(outlook))))
            }
            (None, Some(end)) if !end.is_empty() => {
                let years = years_through(&self.reporting_date, end);
                let years = years.ok_or("reporting_date and maturity_date: use year-month-day")?;
                over_a_life(yearly, &years).map(Some)
            }
            _ => Ok(None),
        };
        let (chance, lifetime) = match stage {
            1 => {
                let yearly = yearly()?;
                let lifetime = lifetime(&yearly)?;
                (yearly, lifetime)
            }
            2 => {
                let chance = lifetime(&yearly()?)?;
                let chance = chance.ok_or("lifetime_pd or maturity_date is needed in stage 2")?;
                (chance.clone(), Some(chance))
            }
            3 => (one(), Some(one())),
            other => return Err(format!("expected_credit_loss_stage {other}: use 1, 2 or 3")),
        };
        let expected = asset.carrying_amount.times(&chance).times(&given).round(2);
        Ok(Loss {
            chance,
            lifetime,
            given,
            expected,
        })
    }
}

/// How each asset has to be measured, what is expected to be lost on it, and what it stands at.
///
/// Until 2026-12-26 a derivative kept at cost stayed there, every fair value had gone up by 2%, and the chance of a loss
/// over the whole life was ten times that of a year.
pub fn classify_from_json(payload: &Value) -> Result<Value, String> {
    let request: Holding = read(payload)?;
    let outlook = request.outlook()?;
    let (mut classes, mut losses, mut measured) = (vec![], vec![], vec![]);
    let mut stages = [Money::zero(), Money::zero(), Money::zero()];
    let mut at_cost = Money::zero();
    // through the other income, and through the profit
    let mut at_value = [Some(Money::zero()), Some(Money::zero())];
    let mut missing = Vec::new();
    for asset in &request.financial_assets {
        let named = |problem: String| format!("asset {}: {problem}", asset.asset_id);
        not_below_zero(&asset.effective_interest_rate, "effective_interest_rate").map_err(named)?;
        let debt = match asset.asset_type.as_str() {
            "debt" => true,
            "equity" | "derivative" => false,
            other => {
                let words = "use debt, equity or derivative";
                return Err(named(format!("asset_type {other:?}: {words}")));
            }
        };
        let model = match asset.category.as_str() {
            "amortized_cost" => "hold_to_collect",
            "FVOCI" => "hold_to_collect_sell",
            "FVTPL" => "other",
            other => {
                let words = "use amortized_cost, FVOCI or FVTPL";
                return Err(named(format!("category {other:?}: {words}")));
            }
        };
        let passed = debt && asset.sppi_passed.unwrap_or(true);
        // shares can be kept out of the profit by choice; nothing else can without passing
        let chosen = asset.asset_type == "equity" && asset.category == "FVOCI";
        let class = if passed || chosen {
            asset.category.as_str()
        } else {
            "FVTPL"
        };
        classes.push(json!({
            "asset_id": asset.asset_id,
            "business_model": model,
            "sppi_test": if passed { "passed" } else { "failed" },
            "classification": class,
            "measurement_basis": class,
            "reclassification_required": class != asset.category,
        }));

        let gross = &asset.carrying_amount;
        let expected = if debt && class != "FVTPL" {
            let loss = request.loss(asset, &outlook).map_err(named)?;
            let stage = asset.expected_credit_loss_stage.unwrap_or(1);
            let in_stage = |of: u8| {
                if of == stage {
                    loss.expected.clone()
                } else {
                    Money::zero()
                }
            };
            let place = &mut stages[usize::from(stage) - 1];
            *place = place.plus(&loss.expected);
            losses.push(json!({
                "asset_id": asset.asset_id,
                "probability_of_default": text(&loss.chance, 4),
                "loss_given_default": loss.given,
                "exposure_at_default": as_sent(gross),
                "lifetime_pd": text_or_null(loss.lifetime.as_ref(), 4),
                "stage_1_ecl": text(&in_stage(1), 2),
                "stage_2_ecl": text(&in_stage(2), 2),
                "stage_3_ecl": text(&in_stage(3), 2),
                "impairment": text(&loss.expected, 2),
            }));
            loss.expected
        } else {
            Money::zero()
        };
        // once the loss has happened, interest is earned on what is left
        let earning = if asset.expected_credit_loss_stage == Some(3) {
            gross.minus(&expected)
        } else {
            gross.clone()
        };
        let (end, change) = if class == "amortized_cost" {
            let end = gross.minus(&expected);
            at_cost = at_cost.plus(&end);
            (Some(end), Some(Money::zero()))
        } else {
            if asset.fair_value.is_none() {
                missing.push(format!("the fair_value of {}", asset.asset_id));
            }
            let total = &mut at_value[usize::from(class == "FVTPL")];
            let value = asset.fair_value.clone();
            *total = total.take().zip(value).map(|(all, value)| all.plus(&value));
            let change = asset.fair_value.as_ref().map(|value| value.minus(gross));
            (asset.fair_value.clone(), change)
        };
        measured.push(json!({
            "asset_id": asset.asset_id,
            "initial_measurement": as_sent(gross),
            "effective_interest_rate": asset.effective_interest_rate,
            "interest_revenue": text(&earning.times(&asset.effective_interest_rate), 2),
            "impairment_charge": text(&expected, 2),
            "carrying_amount_end": text_or_null(end.as_ref(), 2),
            "fair_value_change": text_or_null(change.as_ref(), 2),
        }));
    }
    let [other_income, profit] = at_value;
    Ok(json!({
        "company_id": request.company_id,
        "reporting_date": request.reporting_date,
        "classifications": classes,
        "ecl_calculations": losses,
        "measurements": measured,
        "total_amortized_cost": text(&at_cost, 2),
        "total_fvoci": text_or_null(other_income.as_ref(), 2),
        "total_fvtpl": text_or_null(profit.as_ref(), 2),
        "total_ecl": text(&Money::sum(stages.iter()), 2),
        "stage_1_ecl": text(&stages[0], 2),
        "stage_2_ecl": text(&stages[1], 2),
        "stage_3_ecl": text(&stages[2], 2),
        "missing_figures": missing,
    }))
}

/// Whether only the principal and interest on it are paid.
pub fn principal_and_interest_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        instrument_type: String,
        principal_amount: Money,
        interest_type: String,
        #[serde(default)]
        contingency_feature: String,
        #[serde(default)]
        notional_linked: bool,
    }
    let request: Request = read(payload)?;
    let mut failed = Vec::new();
    match request.interest_type.as_str() {
        "contingent" => failed.push("Contingent interest payments"),
        "leveraged" | "inverse" => failed.push("Interest that is not only for time and credit"),
        "equity_linked" | "commodity_linked" | "profit_linked" => {
            failed.push("Interest linked to something else")
        }
        _ => {}
    }
    if request.contingency_feature == "credit_sensitive" {
        failed.push("Credit-sensitive payments");
    }
    if request.notional_linked {
        failed.push("Returns linked to notional");
    }
    Ok(json!({
        "instrument_type": request.instrument_type,
        "principal_amount": as_sent(&request.principal_amount),
        "sppi_test_passed": failed.is_empty(),
        "failed_criteria": failed,
        "classification_if_passed": "amortized_cost or FVOCI",
        "classification_if_failed": "FVTPL",
    }))
}

/// Why assets are held, and how that has them measured.
///
/// What is held for trading is measured at fair value through the profit however often it is sold; until 2026-12-26
/// frequent sales took it out of there. Assets held to collect that are often sold have to be looked at again.
pub fn business_model_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        holding_purpose: String,
        sales_frequency: String,
        sales_proceeds: Money,
        total_income: Money,
        /// How they are measured now.
        #[serde(default)]
        current_basis: Option<String>,
    }
    let request: Request = read(payload)?;
    let (model, basis) = match request.holding_purpose.as_str() {
        "collect_principal" => ("hold to collect", "amortized_cost"),
        "collect_and_sell" => ("hold to collect and sell", "FVOCI"),
        _ => ("trading or other", "FVTPL"),
    };
    let frequent = request.sales_frequency == "frequent";
    let income = Some(&request.total_income).filter(|income| **income > Money::zero());
    let part = income.and_then(|income| ratio(&request.sales_proceeds, income));
    let changes = request.current_basis.as_ref().map(|now| now != basis);
    Ok(json!({
        "holding_purpose": request.holding_purpose,
        "sales_frequency": request.sales_frequency,
        "sales_proceeds_ratio": text_or_null(part.as_ref(), 4),
        "business_model_assessed": model,
        "measurement_basis": basis,
        "reclassification_required": changes,
        "needs_review": frequent && basis == "amortized_cost",
    }))
}

/// The amount, the chance to lose it and the part that is lost, brought back to today.
pub fn expected_loss_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        exposure_at_default: Money,
        probability_of_default: Money,
        loss_given_default: Money,
        #[serde(default)]
        discount_rate: Money,
        #[serde(default)]
        time_to_default_years: Money,
    }
    let request: Request = read(payload)?;
    from_zero_to(&request.probability_of_default, 1, "probability_of_default")?;
    from_zero_to(&request.loss_given_default, 1, "loss_given_default")?;
    not_below_zero(&request.discount_rate, "discount_rate")?;
    not_below_zero(&request.time_to_default_years, "time_to_default_years")?;
    let loss = request
        .exposure_at_default
        .times(&request.probability_of_default)
        .times(&request.loss_given_default);
    let today = if request.discount_rate.is_zero() {
        loss.clone()
    } else {
        let yearly = one().plus(&request.discount_rate);
        loss.over(&over_years(&yearly, &request.time_to_default_years)?)
    };
    Ok(json!({
        "exposure_at_default": as_sent(&request.exposure_at_default),
        "probability_of_default": request.probability_of_default,
        "loss_given_default": request.loss_given_default,
        "undiscounted_ecl": text(&loss, 2),
        "discount_rate": request.discount_rate,
        "time_to_default_years": request.time_to_default_years,
        "discounted_ecl": text(&today, 2),
    }))
}

/// What customers will not pay, by how late they are.
///
/// Every age needs its rate; until 2026-12-26 one without was given 1%. `forward_looking_adjustment` of 0.2 makes each rate
/// a fifth higher.
pub fn customers_loss_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        trade_receivables_ageing: Vec<(String, Money)>,
        #[serde(default)]
        historical_loss_rates: Vec<(String, Money)>,
        #[serde(default)]
        forward_looking_adjustment: Money,
    }
    let request: Request = read(payload)?;
    let outlook = one().plus(&request.forward_looking_adjustment);
    not_below_zero(&outlook, "1 and the forward_looking_adjustment")?;
    let (mut ages, mut total, mut owed) = (Vec::new(), Money::zero(), Money::zero());
    for (age, amount) in &request.trade_receivables_ageing {
        let rates = &request.historical_loss_rates;
        let found = rates.iter().find(|(name, _)| name == age);
        let (_, rate) = found.ok_or_else(|| format!("historical_loss_rates has no {age:?}"))?;
        from_zero_to(rate, 1, &format!("the rate of {age:?}"))?;
        let adjusted = at_most_one(rate.times(&outlook));
        let loss = amount.times(&adjusted).round(2);
        ages.push(json!({
            "bucket": age,
            "amount": as_sent(amount),
            "loss_rate": rate,
            "forward_adjusted_rate": adjusted,
            "ecl": text(&loss, 2),
        }));
        total = total.plus(&loss);
        owed = owed.plus(amount);
    }
    Ok(json!({
        "age_breakdown": ages,
        "total_trade_receivables": text(&owed, 2),
        "total_ecl": text(&total, 2),
        "ecl_coverage_ratio": text_or_null(ratio(&total, &owed).as_ref(), 4),
    }))
}

/// Whether a hedge moves with what it protects. It works above 0.8, and well above 0.9.
pub fn hedge_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        hedge_type: String,
        hypothetical_derivative: Money,
        actual_hedge_instrument: Money,
        regression_correlation: Money,
    }
    let request: Request = read(payload)?;
    above_zero(&request.hypothetical_derivative, "hypothetical_derivative")?;
    let together = &request.regression_correlation;
    from_zero_to(
        &together.abs(),
        1,
        "regression_correlation, without its sign,",
    )?;
    let above = |tenths: i64| *together > Money::from_i64(tenths).over(&Money::from_i64(10));
    let (well, works) = (above(9), above(8));
    let part = ratio(
        &request.actual_hedge_instrument,
        &request.hypothetical_derivative,
    );
    Ok(json!({
        "hedge_type": request.hedge_type,
        "hedge_ratio": text_or_null(part.as_ref(), 4),
        "regression_correlation": together,
        "effectiveness_score": together,
        "qualitative_assessment": match (well, works) {
            (true, _) => "highly effective",
            (_, true) => "effective",
            _ => "not effective",
        },
        "designated_as_hedge": works,
        "rebalancing_required": works && !well,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(kind: &str, category: &str, stage: u8) -> Value {
        json!({"asset_id": "A1", "asset_type": kind, "category": category,
               "carrying_amount": "1000000", "effective_interest_rate": "0.05",
               "expected_credit_loss_stage": stage})
    }

    fn classify(asset: Value) -> Result<Value, String> {
        classify_from_json(&json!({"company_id": "c-1", "reporting_date": "2026-12-31",
            "financial_assets": [asset], "base_pdg": "0.01", "base_lgd": "0.45"}))
    }

    #[test]
    fn a_good_debt_expects_the_loss_of_a_year() {
        let out = classify(asset("debt", "amortized_cost", 1)).unwrap();
        assert_eq!(out["total_ecl"], "4500.00");
        assert_eq!(out["total_amortized_cost"], "995500.00");
        assert_eq!(out["measurements"][0]["interest_revenue"], "50000.00");
        assert_eq!(out["ecl_calculations"][0]["lifetime_pd"], Value::Null);
    }

    #[test]
    fn a_doubtful_debt_expects_the_loss_of_its_life() {
        let mut one = asset("debt", "amortized_cost", 2);
        assert!(classify(one.clone()).unwrap_err().contains("lifetime_pd"));
        one["maturity_date"] = json!("2028-12-30");
        let out = classify(one.clone()).unwrap();
        // two years of 1%: 1 less 0.99 times 0.99
        assert_eq!(out["ecl_calculations"][0]["lifetime_pd"], "0.0199");
        assert_eq!(out["stage_2_ecl"], "8955.00");
        one["lifetime_pd"] = json!("0.1");
        assert_eq!(classify(one).unwrap()["stage_2_ecl"], "45000.00");
    }

    #[test]
    fn a_lost_debt_earns_on_what_is_left() {
        let out = classify(asset("debt", "amortized_cost", 3)).unwrap();
        assert_eq!(out["stage_3_ecl"], "450000.00");
        assert_eq!(out["measurements"][0]["interest_revenue"], "27500.00");
        assert!(classify(asset("debt", "amortized_cost", 4)).is_err());
    }

    #[test]
    fn a_derivative_is_never_kept_at_cost() {
        let mut one = asset("derivative", "amortized_cost", 1);
        let out = classify(one.clone()).unwrap();
        assert_eq!(out["classifications"][0]["classification"], "FVTPL");
        assert_eq!(out["classifications"][0]["reclassification_required"], true);
        assert_eq!(out["total_fvtpl"], Value::Null);
        assert_eq!(out["missing_figures"][0], "the fair_value of A1");
        one["fair_value"] = json!("1030000");
        let out = classify(one).unwrap();
        assert_eq!(out["total_fvtpl"], "1030000.00");
        assert_eq!(out["measurements"][0]["fair_value_change"], "30000.00");
        assert_eq!(out["total_ecl"], "0.00");
    }

    #[test]
    fn shares_can_stay_out_of_the_profit() {
        let mut one = asset("equity", "FVOCI", 1);
        one["fair_value"] = json!("900000");
        let out = classify(one).unwrap();
        assert_eq!(out["classifications"][0]["classification"], "FVOCI");
        assert_eq!(out["total_fvoci"], "900000.00");
        assert_eq!(out["ecl_calculations"], json!([]));
    }

    #[test]
    fn a_bad_year_raises_the_chance() {
        let mut asked = json!({"financial_assets": [asset("debt", "amortized_cost", 1)],
            "base_pdg": "0.01", "base_lgd": "0.45", "forward_looking_factors": [["growth", "1.2"]]});
        assert_eq!(classify_from_json(&asked).unwrap()["total_ecl"], "4500.00");
        asked["include_macroeconomic"] = json!(true);
        assert_eq!(classify_from_json(&asked).unwrap()["total_ecl"], "5400.00");
        asked["base_lgd"] = Value::Null;
        let error = classify_from_json(&asked).unwrap_err();
        assert!(error.contains("asset A1: loss_given_default"), "{error}");
    }

    #[test]
    fn a_large_asset_keeps_every_digit() {
        let mut one = asset("debt", "amortized_cost", 1);
        one["carrying_amount"] = json!("123456789012345678901.55");
        one["probability_of_default"] = json!("0");
        let out = classify(one).unwrap();
        assert_eq!(out["total_amortized_cost"], "123456789012345678901.55");
    }

    #[test]
    fn only_principal_and_interest_pass() {
        let asked = |interest: &str, feature: &str, linked: bool| {
            principal_and_interest_from_json(&json!({"instrument_type": "bond",
                "principal_amount": "1000", "interest_type": interest,
                "contingency_feature": feature, "notional_linked": linked}))
            .unwrap()
        };
        assert_eq!(asked("fixed", "", false)["sppi_test_passed"], true);
        assert_eq!(asked("equity_linked", "", false)["sppi_test_passed"], false);
        let out = asked("contingent", "credit_sensitive", true);
        assert_eq!(out["failed_criteria"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn what_is_held_for_trading_goes_through_the_profit() {
        let asked = |purpose: &str, now: Value| {
            business_model_from_json(&json!({"holding_purpose": purpose, "current_basis": now,
                "sales_frequency": "frequent", "sales_proceeds": "200", "total_income": "1000"}))
            .unwrap()
        };
        let out = asked("trading", json!("FVOCI"));
        assert_eq!(out["measurement_basis"], "FVTPL");
        assert_eq!(out["reclassification_required"], true);
        assert_eq!(out["sales_proceeds_ratio"], "0.2000");
        let out = asked("collect_principal", Value::Null);
        assert_eq!(out["measurement_basis"], "amortized_cost");
        assert_eq!(out["needs_review"], true);
        assert_eq!(out["reclassification_required"], Value::Null);
        assert_eq!(
            asked("collect_and_sell", Value::Null)["needs_review"],
            false
        );
    }

    #[test]
    fn a_later_loss_is_worth_less_today() {
        let mut asked = json!({"exposure_at_default": "1000000", "probability_of_default": "0.02",
            "loss_given_default": "0.5", "discount_rate": "0.1", "time_to_default_years": "2"});
        let out = expected_loss_from_json(&asked).unwrap();
        assert_eq!(out["undiscounted_ecl"], "10000.00");
        assert_eq!(out["discounted_ecl"], "8264.46");
        asked["discount_rate"] = json!("0");
        assert_eq!(
            expected_loss_from_json(&asked).unwrap()["discounted_ecl"],
            "10000.00"
        );
        asked["probability_of_default"] = json!("2");
        assert!(expected_loss_from_json(&asked).is_err());
    }

    #[test]
    fn customers_who_are_later_lose_more() {
        let mut asked = json!({"trade_receivables_ageing": [["current", "500000"], ["90_days", "100000"]],
            "historical_loss_rates": [["current", "0.005"]], "forward_looking_adjustment": "0.2"});
        assert!(customers_loss_from_json(&asked)
            .unwrap_err()
            .contains("90_days"));
        asked["historical_loss_rates"] = json!([["current", "0.005"], ["90_days", "0.9"]]);
        let out = customers_loss_from_json(&asked).unwrap();
        assert_eq!(out["age_breakdown"][0]["ecl"], "3000.00");
        // never more than what is owed
        assert_eq!(out["age_breakdown"][1]["ecl"], "100000.00");
        assert_eq!(out["ecl_coverage_ratio"], "0.1717");
    }

    #[test]
    fn a_hedge_has_to_move_with_what_it_protects() {
        let asked = |together: &str| {
            hedge_from_json(
                &json!({"hedge_type": "cash_flow", "hypothetical_derivative": "1000000",
                "actual_hedge_instrument": "900000", "regression_correlation": together}),
            )
        };
        let out = asked("0.85").unwrap();
        assert_eq!(out["hedge_ratio"], "0.9000");
        assert_eq!(out["qualitative_assessment"], "effective");
        assert_eq!(out["rebalancing_required"], true);
        assert_eq!(asked("0.95").unwrap()["rebalancing_required"], false);
        assert_eq!(asked("0.8").unwrap()["designated_as_hedge"], false);
        assert!(asked("1.2").is_err());
    }
}
