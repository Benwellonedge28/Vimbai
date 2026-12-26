//! What a company is worth, in several ways, and what its money costs.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    above_zero, as_sent, from_zero_to, hundredths, not_below_zero, percent, ratio, read, text,
    text_or_null,
};
use vimbai_common::Money;

use crate::time_value::{all_today, forever, growth, periods, worth_today};

#[derive(Debug, Clone, Deserialize)]
struct Company {
    company_id: String,
    ebitda: Money,
    net_income: Money,
    total_debt: Money,
    cash: Money,
    shares_outstanding: Money,
    share_price: Money,
    #[serde(default)]
    dividend_per_share: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Projection {
    projection_years: Money,
    base_revenue: Money,
    revenue_cagr: Money,
    ebitda_margin: Money,
    depreciation_rate: Money,
    capex_rate: Money,
    tax_rate: Money,
    discount_rate: Money,
    terminal_growth_rate: Money,
    net_debt: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Comparable {
    ev: Money,
    ebitda: Money,
    total_equity: Money,
    net_income: Money,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
struct ValuationRequest {
    company: Company,
    #[serde(default)]
    valuation_date: String,
    #[serde(default = "yes")]
    include_dcf: bool,
    #[serde(default = "yes")]
    include_comparables: bool,
    #[serde(default = "yes")]
    include_ddm: bool,
    dcf_inputs: Option<Projection>,
    #[serde(default)]
    comparables: Vec<Comparable>,
    required_return: Option<Money>,
    dividend_growth_rate: Option<Money>,
}

/// One way to a value: what a share is worth by it, and how it got there.
struct Method {
    per_share: Money,
    shown: Value,
}

fn positive(amount: &Money) -> bool {
    *amount > Money::zero()
}

/// The free cash of every projected year and of all the years after, as it is worth today.
///
/// Free cash is the profit after tax and depreciation, with the depreciation put back and the new equipment taken off. After the
/// last projected year it grows by `terminal_growth_rate`.
fn projected(company: &Company, dcf: &Projection) -> Result<Method, String> {
    above_zero(&dcf.projection_years, "projection_years")?;
    let years = periods(&dcf.projection_years, "projection_years")?;
    from_zero_to(&dcf.tax_rate, 1, "tax_rate")?;
    let one = Money::from_i64(1);
    let taxed = dcf
        .ebitda_margin
        .minus(&dcf.depreciation_rate)
        .times(&one.minus(&dcf.tax_rate));
    let free = taxed.plus(&dcf.depreciation_rate).minus(&dcf.capex_rate);
    let grows = growth(&dcf.revenue_cagr)?;
    let mut flow = dcf.base_revenue.times(&free);
    let flows: Vec<Money> = (0..years)
        .map(|_| {
            flow = flow.times(&grows);
            flow.clone()
        })
        .collect();

    let projections = Money::sum(&all_today(&flows, &dcf.discount_rate)?);
    let next = flow.times(&growth(&dcf.terminal_growth_rate)?);
    let after = forever(&next, &dcf.discount_rate, &dcf.terminal_growth_rate)?;
    let after_today = worth_today(&after, &dcf.discount_rate, years)?;
    let enterprise = projections.plus(&after_today);
    let equity = enterprise.minus(&dcf.net_debt);
    let per_share = equity.over(&company.shares_outstanding);
    let ebitda = dcf.base_revenue.times(&dcf.ebitda_margin);
    let times =
        |of: &Money, by: &Money| text_or_null(ratio(of, by).filter(|_| positive(by)).as_ref(), 4);
    let shown = json!({
        "present_value_of_projections": text(&projections, 2),
        "terminal_value": text(&after, 2),
        "present_value_of_terminal_value": text(&after_today, 2),
        "enterprise_value": text(&enterprise, 2),
        "less_net_debt": as_sent(&dcf.net_debt),
        "equity_value": text(&equity, 2),
        "value_per_share": text(&per_share, 4),
        "implied_ebitda_multiple": times(&enterprise, &ebitda),
        "implied_pe_ratio": times(&equity, &company.net_income),
    });
    Ok(Method { per_share, shown })
}

/// What a figure above zero is multiplied by to come to a price, on average over the companies that have one.
fn average_multiple<'a>(of: impl Iterator<Item = (&'a Money, &'a Money)>) -> Option<Money> {
    let all: Vec<Money> = of
        .filter(|(_, figure)| positive(figure))
        .map(|(price, figure)| price.over(figure))
        .collect();
    ratio(&Money::sum(&all), &Money::from_u64(all.len() as u64))
}

/// What similar companies are worth, carried over to this one.
///
/// There are two ways, and the value is their average, or the one that there is: the price of the whole business over the
/// earnings before interest, tax and depreciation, less the debt and with the cash, and the price of the shares over the profit.
/// A way for which this company or all the others make a loss gives nothing.
fn compared(company: &Company, others: &[Comparable]) -> Option<Method> {
    let business = average_multiple(others.iter().map(|other| (&other.ev, &other.ebitda)));
    let shares = average_multiple(
        others
            .iter()
            .map(|other| (&other.total_equity, &other.net_income)),
    );
    let by_business = business
        .as_ref()
        .filter(|_| positive(&company.ebitda))
        .map(|times| {
            company
                .ebitda
                .times(times)
                .minus(&company.total_debt)
                .plus(&company.cash)
        });
    let by_shares = shares
        .as_ref()
        .filter(|_| positive(&company.net_income))
        .map(|times| company.net_income.times(times));
    let ways: Vec<Money> = by_business.into_iter().chain(by_shares).collect();
    let equity = ratio(&Money::sum(&ways), &Money::from_u64(ways.len() as u64))?;
    let per_share = equity.over(&company.shares_outstanding);
    let premium = percent(&company.share_price.minus(&per_share), &per_share)
        .filter(|_| positive(&per_share));
    let shown = json!({
        "method": "Comparable Company Analysis",
        "multiples": { "EV/EBITDA": text_or_null(business.as_ref(), 4), "P/E": text_or_null(shares.as_ref(), 4) },
        "adjusted_equity_value": text(&equity, 2),
        "value_per_share": text(&per_share, 4),
        "premium_discount_to_comps": text_or_null(premium.as_ref(), 2),
    });
    Some(Method { per_share, shown })
}

/// What a share is worth by the dividends it will pay, when they grow by the same part every year.
fn by_dividends(company: &Company, required: &Money, grows: &Money) -> Result<Method, String> {
    let next = company.dividend_per_share.times(&growth(grows)?);
    let per_share = forever(&next, required, grows).map_err(|why| format!("dividends: {why}"))?;
    let against = percent(&per_share.minus(&company.share_price), &company.share_price);
    let shown = json!({
        "value_per_share": text(&per_share, 4),
        "dividend_growth_rate": as_sent(grows),
        "required_return": as_sent(required),
        "valuation_vs_market": text_or_null(against.as_ref(), 2),
    });
    Ok(Method { per_share, shown })
}

/// What a company is worth.
///
/// - the free cash weighs 4, similar companies 4 and the dividends 2. The weights are shared out among the ways that gave a value,
///   so a way that is not there changes nothing about the others. Until 2026-12-26 it counted as a value of nothing;
/// - the dividends need `required_return` and `dividend_growth_rate` from the caller. A company that pays none is not valued by
///   them, and that is not a value of nothing;
/// - `BUY` is above 1.1 times the price of a share, `HOLD` above 0.9 times, and `SELL` the rest. It compares two figures and is
///   no advice. Without a value or a price it is null;
/// - the range is from 0.85 times the lowest to 1.15 times the highest value.
pub fn value_business_from_json(payload: &Value) -> Result<Value, String> {
    let request: ValuationRequest = read(payload)?;
    let company = &request.company;
    let shares = &company.shares_outstanding;
    above_zero(shares, "shares_outstanding")?;
    not_below_zero(&company.share_price, "share_price")?;
    not_below_zero(&company.dividend_per_share, "dividend_per_share")?;
    let mut missing = Vec::new();

    let mut dcf = None;
    if request.include_dcf {
        match &request.dcf_inputs {
            Some(inputs) => dcf = Some(projected(company, inputs)?),
            None => missing.push("dcf_inputs"),
        }
    }
    let mut comparable = None;
    if request.include_comparables {
        if request.comparables.is_empty() {
            missing.push("comparables");
        }
        comparable = compared(company, &request.comparables);
    }
    let mut dividends = None;
    if request.include_ddm && positive(&company.dividend_per_share) {
        match (&request.required_return, &request.dividend_growth_rate) {
            (Some(required), Some(grows)) => {
                dividends = Some(by_dividends(company, required, grows)?)
            }
            (required, grows) => {
                missing.extend(required.is_none().then_some("required_return"));
                missing.extend(grows.is_none().then_some("dividend_growth_rate"));
            }
        }
    }

    let ways: Vec<(&Method, Money)> = [(&dcf, 4), (&comparable, 4), (&dividends, 2)]
        .into_iter()
        .filter_map(|(way, weight)| Some((way.as_ref()?, Money::from_i64(weight))))
        .collect();
    let weighed: Vec<Money> = ways
        .iter()
        .map(|(way, weight)| way.per_share.times(weight))
        .collect();
    let average = ratio(
        &Money::sum(&weighed),
        &Money::sum(ways.iter().map(|(_, weight)| weight)),
    );
    let each = || ways.iter().map(|(way, _)| &way.per_share);
    let whole =
        |per_share: Option<Money>| text_or_null(per_share.map(|one| one.times(shares)).as_ref(), 2);

    let recommendation = average
        .as_ref()
        .filter(|_| positive(&company.share_price))
        .map(|value| {
            if *value > company.share_price.times(&hundredths(110)) {
                "BUY"
            } else if *value > company.share_price.times(&hundredths(90)) {
                "HOLD"
            } else {
                "SELL"
            }
        });
    let shown = |way: Option<Method>| way.map_or(Value::Null, |way| way.shown);
    let low = whole(each().min().map(|low| low.times(&hundredths(85))));
    let high = whole(each().max().map(|high| high.times(&hundredths(115))));
    Ok(json!({
        "company_id": company.company_id,
        "valuation_date": request.valuation_date,
        "value_per_share": text_or_null(average.as_ref(), 4),
        "weighted_average_value": whole(average),
        "value_range_low": low,
        "value_range_high": high,
        "recommendation": recommendation,
        "missing_figures": missing,
        "dcf_valuation": shown(dcf),
        "comparable_valuation": shown(comparable),
        "dividend_discount_valuation": shown(dividends),
    }))
}

/// What the money in a company costs, equity and debt by the share each has. `None` when there is no money in it.
pub(crate) fn weighted_cost(
    equity: &Money,
    its_cost: &Money,
    debt: &Money,
    after_tax: &Money,
) -> Option<Money> {
    ratio(
        &equity.times(its_cost).plus(&debt.times(after_tax)),
        &equity.plus(debt),
    )
}

#[derive(Debug, Clone, Deserialize)]
struct WaccRequest {
    market_cap: Money,
    total_debt: Money,
    cost_of_equity: Money,
    cost_of_debt: Money,
    tax_rate: Money,
}

/// What the money in a company costs on average. Interest is paid before tax, so the debt costs less by the tax on it.
pub fn wacc_from_json(payload: &Value) -> Result<Value, String> {
    let request: WaccRequest = read(payload)?;
    let (equity, debt) = (&request.market_cap, &request.total_debt);
    not_below_zero(equity, "market_cap")?;
    not_below_zero(debt, "total_debt")?;
    from_zero_to(&request.tax_rate, 1, "tax_rate")?;
    let after_tax = request
        .cost_of_debt
        .times(&Money::from_i64(1).minus(&request.tax_rate));
    let capital = equity.plus(debt);
    let rate = |of: Option<Money>| text_or_null(of.as_ref(), 6);
    Ok(json!({
        "market_cap": text(equity, 2),
        "total_debt": text(debt, 2),
        "total_capital": text(&capital, 2),
        "equity_weight": rate(ratio(equity, &capital)),
        "debt_weight": rate(ratio(debt, &capital)),
        "cost_of_equity": as_sent(&request.cost_of_equity),
        "cost_of_debt": as_sent(&request.cost_of_debt),
        "after_tax_cost_of_debt": text(&after_tax, 6),
        "wacc": rate(weighted_cost(equity, &request.cost_of_equity, debt, &after_tax)),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct CapmRequest {
    risk_free_rate: Money,
    market_return: Money,
    beta: Money,
    #[serde(default)]
    size_premium: Money,
    #[serde(default)]
    company_specific_premium: Money,
}

/// What owners ask for their money: what is earned without a risk, what the market earns above that times how much more the share
/// moves, and what is added for a small or a special company.
pub fn capm_from_json(payload: &Value) -> Result<Value, String> {
    let request: CapmRequest = read(payload)?;
    let above = request.market_return.minus(&request.risk_free_rate);
    let cost = request
        .risk_free_rate
        .plus(&request.beta.times(&above))
        .plus(&request.size_premium)
        .plus(&request.company_specific_premium);
    Ok(json!({
        "risk_free_rate": as_sent(&request.risk_free_rate),
        "market_return": as_sent(&request.market_return),
        "beta": as_sent(&request.beta),
        "market_risk_premium": as_sent(&above),
        "size_premium": as_sent(&request.size_premium),
        "company_specific_premium": as_sent(&request.company_specific_premium),
        "cost_of_equity": text(&cost, 6),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct PrecedentRequest {
    transaction_price: Money,
    target_ebitda: Money,
    target_revenue: Money,
    premium_paid: Money,
}

/// How many times its earnings and its revenue a company was sold for.
pub fn precedent_transaction_from_json(payload: &Value) -> Result<Value, String> {
    let request: PrecedentRequest = read(payload)?;
    let times = |figure: &Money| {
        let times = ratio(&request.transaction_price, figure).filter(|_| positive(figure));
        text_or_null(times.as_ref(), 4)
    };
    Ok(json!({
        "transaction_price": text(&request.transaction_price, 2),
        "target_ebitda": text(&request.target_ebitda, 2),
        "target_revenue": text(&request.target_revenue, 2),
        "implied_ev_ebitda": times(&request.target_ebitda),
        "implied_ev_revenue": times(&request.target_revenue),
        "premium_paid": as_sent(&request.premium_paid),
        "control_premium": as_sent(&request.premium_paid),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct BookRequest {
    total_assets: Money,
    intangible_assets: Money,
    total_liabilities: Money,
    preferred_equity: Money,
    minority_interests: Money,
}

/// What the books say a company is worth, and the same without what cannot be touched.
pub fn book_value_from_json(payload: &Value) -> Result<Value, String> {
    let request: BookRequest = read(payload)?;
    let net = request.total_assets.minus(&request.total_liabilities);
    let own = net
        .minus(&request.preferred_equity)
        .minus(&request.minority_interests);
    Ok(json!({
        "total_assets": text(&request.total_assets, 2),
        "total_liabilities": text(&request.total_liabilities, 2),
        "intangible_assets": text(&request.intangible_assets, 2),
        "tangible_book_value": text(&net.minus(&request.intangible_assets), 2),
        "book_value_of_equity": text(&own, 2),
        "preferred_equity": text(&request.preferred_equity, 2),
        "minority_interests": text(&request.minority_interests, 2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn company() -> Value {
        json!({ "company_id": "c1", "ebitda": 200, "net_income": 100, "total_debt": 300, "cash": 100,
                "shares_outstanding": 100, "share_price": 10, "dividend_per_share": 0 })
    }

    /// Free cash of 110 after a year and then for ever: 1,100 at a tenth.
    fn level() -> Value {
        json!({ "projection_years": 1, "base_revenue": 1100, "revenue_cagr": 0, "ebitda_margin": 0.1,
                "depreciation_rate": 0, "capex_rate": 0, "tax_rate": 0, "discount_rate": 0.1,
                "terminal_growth_rate": 0, "net_debt": 100 })
    }

    fn other() -> Value {
        json!({ "company_name": "Other", "ev": 800, "ebitda": 100, "total_equity": 600, "net_income": 50 })
    }

    #[test]
    fn a_way_that_is_not_there_does_not_count_as_nothing() {
        let out = value_business_from_json(&json!({ "company": company(), "dcf_inputs": level() }))
            .unwrap();
        assert_eq!(out["dcf_valuation"]["enterprise_value"], "1100.00");
        assert_eq!(out["weighted_average_value"], "1000.00");
        assert_eq!(out["value_per_share"], "10.0000");
        assert_eq!(out["value_range_low"], "850.00");
        assert_eq!(out["value_range_high"], "1150.00");
        assert_eq!(out["recommendation"], "HOLD");
        assert_eq!(out["missing_figures"], json!(["comparables"]));
    }

    #[test]
    fn the_ways_weigh_four_four_and_two() {
        let mut firm = company();
        firm["dividend_per_share"] = json!(1);
        let asked = json!({ "company": firm, "dcf_inputs": level(), "comparables": [other()],
                            "required_return": 0.15, "dividend_growth_rate": 0.05 });
        let out = value_business_from_json(&asked).unwrap();
        // 200 x 8 - 300 + 100 = 1400, and 100 x 12 = 1200
        assert_eq!(
            out["comparable_valuation"]["adjusted_equity_value"],
            "1300.00"
        );
        assert_eq!(
            out["comparable_valuation"]["premium_discount_to_comps"],
            "-23.08"
        );
        // 1.05 / 0.1
        assert_eq!(
            out["dividend_discount_valuation"]["value_per_share"],
            "10.5000"
        );
        assert_eq!(
            out["dividend_discount_valuation"]["valuation_vs_market"],
            "5.00"
        );
        // (10 x 4 + 13 x 4 + 10.5 x 2) / 10
        assert_eq!(out["value_per_share"], "11.3000");
        assert_eq!(out["recommendation"], "BUY");
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn dividends_need_the_return_and_the_growth_from_the_caller() {
        let mut firm = company();
        firm["dividend_per_share"] = json!(1);
        let mut asked =
            json!({ "company": firm, "include_dcf": false, "include_comparables": false });
        let out = value_business_from_json(&asked).unwrap();
        assert!(out["dividend_discount_valuation"].is_null());
        assert!(out["weighted_average_value"].is_null());
        assert!(out["recommendation"].is_null());
        assert_eq!(
            out["missing_figures"],
            json!(["required_return", "dividend_growth_rate"])
        );
        asked["required_return"] = json!(0.05);
        asked["dividend_growth_rate"] = json!(0.05);
        assert!(value_business_from_json(&asked)
            .unwrap_err()
            .starts_with("dividends:"));
        asked["company"]["dividend_per_share"] = json!(0);
        assert_eq!(
            value_business_from_json(&asked).unwrap()["missing_figures"],
            json!([])
        );
    }

    #[test]
    fn a_loss_has_no_multiple() {
        let loss = json!({ "ev": 800, "ebitda": 100, "total_equity": 600, "net_income": -50 });
        let asked = json!({ "company": company(), "include_dcf": false, "comparables": [loss] });
        let out = value_business_from_json(&asked).unwrap();
        assert!(out["comparable_valuation"]["multiples"]["P/E"].is_null());
        assert_eq!(
            out["comparable_valuation"]["adjusted_equity_value"],
            "1400.00"
        );
        let nothing = json!({ "ev": 800, "ebitda": 0, "total_equity": 600, "net_income": 0 });
        let asked = json!({ "company": company(), "include_dcf": false, "comparables": [nothing] });
        assert!(value_business_from_json(&asked).unwrap()["comparable_valuation"].is_null());
    }

    #[test]
    fn after_the_projection_the_cash_grows_by_the_terminal_rate() {
        let mut inputs = level();
        inputs["revenue_cagr"] = json!(0.5);
        inputs["terminal_growth_rate"] = json!(0.05);
        let asked = |inputs: Value| {
            value_business_from_json(&json!({ "company": company(), "dcf_inputs": inputs }))
        };
        // 165 after a year, then 173.25 growing by a twentieth: 173.25 / 0.05
        assert_eq!(
            asked(inputs.clone()).unwrap()["dcf_valuation"]["terminal_value"],
            "3465.00"
        );
        inputs["terminal_growth_rate"] = json!(0.1);
        assert!(asked(inputs.clone())
            .unwrap_err()
            .contains("above the growth"));
        inputs["projection_years"] = json!(0);
        assert!(asked(inputs).is_err());
    }

    #[test]
    fn free_cash_is_after_tax_and_new_equipment() {
        let mut inputs = level();
        for (name, value) in [
            ("ebitda_margin", "0.2"),
            ("depreciation_rate", "0.05"),
            ("capex_rate", "0.04"),
            ("tax_rate", "0.2"),
        ] {
            inputs[name] = json!(value);
        }
        // 1100 x ((0.2 - 0.05) x 0.8 + 0.05 - 0.04) = 143
        let out = value_business_from_json(&json!({ "company": company(), "dcf_inputs": inputs }))
            .unwrap();
        assert_eq!(out["dcf_valuation"]["enterprise_value"], "1430.00");
        assert_eq!(out["dcf_valuation"]["implied_ebitda_multiple"], "6.5000");
    }

    #[test]
    fn a_company_without_shares_is_refused_and_one_without_a_price_gets_no_signal() {
        let asked = |name: &str| {
            let mut firm = company();
            firm[name] = json!(0);
            value_business_from_json(&json!({ "company": firm, "dcf_inputs": level() }))
        };
        assert!(asked("shares_outstanding")
            .unwrap_err()
            .contains("shares_outstanding"));
        let out = asked("share_price").unwrap();
        assert!(out["recommendation"].is_null());
        assert_eq!(out["weighted_average_value"], "1000.00");
    }

    #[test]
    fn a_very_large_company_keeps_every_digit() {
        let mut inputs = level();
        inputs["base_revenue"] = json!("1000000000000000000000.10");
        let out = value_business_from_json(&json!({ "company": company(), "dcf_inputs": inputs }))
            .unwrap();
        assert_eq!(
            out["dcf_valuation"]["enterprise_value"],
            "1000000000000000000000.10"
        );
    }

    #[test]
    fn what_the_money_costs() {
        let asked = |equity: i64, debt: i64| {
            wacc_from_json(
                &json!({ "market_cap": equity, "total_debt": debt, "cost_of_equity": 0.1,
                                    "cost_of_debt": 0.05, "tax_rate": 0.25 }),
            )
            .unwrap()
        };
        assert_eq!(asked(60, 40)["wacc"], "0.075000");
        assert_eq!(asked(60, 40)["equity_weight"], "0.600000");
        assert!(asked(0, 0)["wacc"].is_null());
        let capm =
            capm_from_json(&json!({ "risk_free_rate": 0.05, "market_return": 0.12, "beta": 1.2 }))
                .unwrap();
        assert_eq!(capm["cost_of_equity"], "0.134000");
        assert_eq!(capm["market_risk_premium"], "0.07");
    }

    #[test]
    fn a_sale_and_the_books() {
        let sold = precedent_transaction_from_json(
            &json!({ "transaction_price": 45, "target_ebitda": 5, "target_revenue": 0, "premium_paid": 0.25 }),
        )
        .unwrap();
        assert_eq!(sold["implied_ev_ebitda"], "9.0000");
        assert!(sold["implied_ev_revenue"].is_null());
        let book = book_value_from_json(&json!({ "total_assets": 9, "intangible_assets": 1, "total_liabilities": 5,
                                                 "preferred_equity": 0.5, "minority_interests": 0.25 }))
        .unwrap();
        assert_eq!(book["tangible_book_value"], "3.00");
        assert_eq!(book["book_value_of_equity"], "3.25");
    }
}
