//! What a company earns for those who own it: the return on the equity taken apart, how hard its assets work, the cash it
//! returns on its capital, what it makes above the cost of that capital, and the profit for each share.
//!
//! What an industry does is never known here. A comparison with it is made with the figures the caller sends, and is null
//! without them.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{
    above_zero, as_sent, from_zero_to, hundredths, not_below_zero, read, text, Lines,
};
use vimbai_common::Money;

use crate::{days, days_in_year, mean, minus, over, plus, shown};

/// A word for how high a figure is: the first when it is above the first limit, the second above the second, else the third.
fn band(
    figure: Option<&Money>,
    limits: [i64; 2],
    words: [&'static str; 3],
) -> Option<&'static str> {
    let figure = figure?;
    Some(if *figure > hundredths(limits[0]) {
        words[0]
    } else if *figure > hundredths(limits[1]) {
        words[1]
    } else {
        words[2]
    })
}

/// A number of things as a JSON number, or as text when it is too long to be one.
fn whole(value: &Money) -> Value {
    let digits = value.truncate().to_fixed(0);
    digits
        .parse::<i64>()
        .map_or_else(|_| Value::from(digits), Value::from)
}

#[derive(Debug, Clone, Deserialize)]
struct DuPontRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    revenue: Money,
    net_income: Money,
    ebt: Money,
    ebit: Money,
    total_assets: Money,
    total_equity: Money,
    #[serde(default)]
    industry_avg_roe: Option<Money>,
}

/// The return on the equity as the product of three factors, and of five.
///
/// - the margin, the turnover of the assets and how much is borrowed; then the margin again in three parts: what tax leaves,
///   what interest leaves, and the margin before both;
/// - each factor is worked out from the figures and rounded last, so both products are the profit over the equity;
/// - a factor of nothing is null, and so is a return that needs it. Without equity there is no return on it;
/// - `industry_avg_roe` is in hundredths and comes from the caller.
///
/// Until 2026-12-26 every industry returned 15%.
pub fn du_pont_from_json(payload: &Value) -> Result<Value, String> {
    let request: DuPontRequest = read(payload)?;
    let [revenue, profit, before_tax, before_interest, assets, equity] = [
        &request.revenue,
        &request.net_income,
        &request.ebt,
        &request.ebit,
        &request.total_assets,
        &request.total_equity,
    ]
    .map(Some);
    let margin = over(profit, revenue);
    let turnover = over(revenue, assets);
    let leverage = over(assets, equity);
    let tax = over(profit, before_tax);
    let interest = over(before_tax, before_interest);
    let operating = over(before_interest, revenue);
    let whole_return = over(profit, equity).filter(|_| margin.is_some() && turnover.is_some());
    let five = whole_return
        .clone()
        .filter(|_| tax.is_some() && interest.is_some());
    let in_hundred = whole_return
        .as_ref()
        .map(|part| part.times(&Money::from_i64(100)));
    let gap = minus(in_hundred.as_ref(), request.industry_avg_roe.as_ref());

    let four = |figure: &Option<Money>| shown(figure.clone(), 4);
    let hundred = |figure: &Option<Money>| {
        shown(
            figure
                .as_ref()
                .map(|part| part.times(&Money::from_i64(100))),
            2,
        )
    };
    let borrowed = leverage.as_ref().map(|times| {
        if *times < Money::from_i64(2) {
            "Conservative"
        } else if *times < Money::from_i64(3) {
            "Moderate"
        } else {
            "Aggressive"
        }
    });
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "du_pont_metrics": {
            "net_profit_margin": four(&margin),
            "asset_turnover": four(&turnover),
            "financial_leverage": four(&leverage),
            "tax_burden": four(&tax),
            "interest_burden": four(&interest),
            "return_on_equity": four(&whole_return),
        },
        "three_factor_breakdown": {
            "net_profit_margin": four(&margin),
            "asset_turnover": four(&turnover),
            "financial_leverage": four(&leverage),
            "calculated_roe": four(&whole_return),
        },
        "five_factor_breakdown": {
            "tax_burden": four(&tax),
            "interest_burden": four(&interest),
            "operating_margin": four(&operating),
            "asset_turnover": four(&turnover),
            "financial_leverage": four(&leverage),
            "calculated_roe": four(&five),
        },
        "roe_contribution": {
            "profit_margin_contribution": hundred(&margin),
            "asset_turnover_contribution": hundred(&turnover),
            "financial_leverage_contribution": hundred(&leverage),
            "tax_efficiency": hundred(&tax),
            "interest_impact": hundred(&interest),
        },
        "peer_comparison": {
            "industry_avg_roe": shown(request.industry_avg_roe, 2),
            "company_roe": shown(in_hundred, 2),
            "vs_industry": shown(gap, 2),
        },
        "conclusions": {
            "profitability": band(margin.as_ref(), [10, 5], ["Strong", "Moderate", "Weak"]),
            "efficiency": band(turnover.as_ref(), [150, 100], ["High", "Moderate", "Low"]),
            "leverage": borrowed,
        },
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct TurnoverRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    revenue: Money,
    cost_of_goods_sold: Money,
    total_assets: Money,
    fixed_assets: Money,
    current_assets: Money,
    current_liabilities: Money,
    accounts_receivable: Money,
    inventory: Money,
    accounts_payable: Money,
    #[serde(default)]
    days_in_year: Option<Money>,
    #[serde(default)]
    industry_benchmark: Map<String, Value>,
}

/// How many times a year the assets come back as revenue, and how many days the money is away.
///
/// - more than one and a half times is efficient, more than once is moderate;
/// - the days are added first and cut to whole days at the end; more than 90 of them is long;
/// - an asset turnover or a stock turnover below the industry's is named when the caller sends that figure in
///   `industry_benchmark`.
///
/// Until 2026-12-26 every industry turned its assets 1.5 times, its fixed assets 3, its customers 8 and its stock 6 times.
pub fn asset_turnover_from_json(payload: &Value) -> Result<Value, String> {
    let request: TurnoverRequest = read(payload)?;
    let year = days_in_year(request.days_in_year)?;
    let (revenue, cogs) = (Some(&request.revenue), Some(&request.cost_of_goods_sold));
    let (owed_to_us, stock) = (Some(&request.accounts_receivable), Some(&request.inventory));
    let owed_by_us = Some(&request.accounts_payable);
    let working = request.current_assets.minus(&request.current_liabilities);
    let assets = over(revenue, Some(&request.total_assets));
    let stock_turns = over(cogs, stock);
    let cycle = minus(
        plus(
            days(owed_to_us, revenue, &year).as_ref(),
            days(stock, cogs, &year).as_ref(),
        )
        .as_ref(),
        days(owed_by_us, cogs, &year).as_ref(),
    );

    let industry = Lines::of(&request.industry_benchmark);
    let mut benchmark = Map::new();
    for name in request.industry_benchmark.keys() {
        benchmark.insert(
            name.clone(),
            json!(industry.read(name)?.as_ref().map(as_sent)),
        );
    }
    let under = |figure: &Option<Money>, name: &str| -> Result<bool, String> {
        let limit = industry.read(name)?;
        Ok(figure
            .as_ref()
            .zip(limit)
            .is_some_and(|(figure, limit)| *figure < limit))
    };
    let mut areas = Vec::new();
    if under(&assets, "total_asset_turnover")? {
        areas.push("Total asset utilization below industry average");
    }
    if under(&stock_turns, "inventory_turnover")? {
        areas.push("Inventory management could be improved");
    }
    if cycle
        .as_ref()
        .is_some_and(|days| *days > Money::from_i64(90))
    {
        areas.push("Cash conversion cycle is lengthy");
    }
    if areas.is_empty() {
        areas.push("Asset utilization is in line with expectations");
    }
    let assessment = band(
        assets.as_ref(),
        [150, 100],
        ["efficient", "moderate", "inefficient"],
    );
    let recommendations: &[&str] = if assessment == Some("inefficient") {
        &[
            "Optimize working capital management",
            "Improve inventory turnover",
            "Review credit policies for receivables",
            "Negotiate better payment terms with suppliers",
        ]
    } else {
        &["Continue monitoring efficiency metrics"]
    };
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "turnover_metrics": {
            "total_asset_turnover": shown(assets, 2),
            "fixed_asset_turnover": shown(over(revenue, Some(&request.fixed_assets)), 2),
            "working_capital_turnover": shown(over(revenue, Some(&working)), 2),
            "receivables_turnover": shown(over(revenue, owed_to_us), 2),
            "inventory_turnover": shown(stock_turns, 2),
            "payables_turnover": shown(over(cogs, owed_by_us), 2),
            "cash_conversion_cycle": cycle.as_ref().map(whole),
        },
        "industry_benchmark": benchmark,
        "efficiency_assessment": assessment,
        "improvement_areas": areas,
        "recommendations": recommendations,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct CashYear {
    #[serde(default)]
    period: String,
    operating_cash_flow: Money,
    capital_expenditures: Money,
    total_assets: Money,
    current_liabilities: Money,
}

impl CashYear {
    fn free(&self) -> Money {
        self.operating_cash_flow.minus(&self.capital_expenditures)
    }

    fn invested(&self) -> Money {
        self.total_assets.minus(&self.current_liabilities)
    }

    fn returned(&self) -> Option<Money> {
        over(Some(&self.free()), Some(&self.invested()))
    }
}

#[derive(Debug, Clone, Deserialize)]
struct CroicRequest {
    #[serde(default)]
    company_id: String,
    #[serde(flatten)]
    now: CashYear,
    #[serde(default)]
    history: Vec<CashYear>,
    #[serde(default)]
    periods: Vec<String>,
    #[serde(default)]
    industry_benchmark: Option<Money>,
}

/// The years the average is taken of: this one and the four before it.
const AVERAGE_OVER: usize = 5;

/// The cash that is left after what was bought, over the capital that is in the company.
///
/// - `history` has the figures of the earlier years, the oldest first, and each of them has its own return. A year that is only
///   named in `periods` has none, and is in `missing_figures`;
/// - the average is of this year and up to four before it, and `years_in_average` says how many. This year alone is no average;
/// - more than 15% is excellent, 10% good and 5% fair;
/// - without capital there is no return on it.
///
/// Until 2026-12-26 every earlier year returned nine tenths of this one, and every industry 12%.
pub fn croic_from_json(payload: &Value) -> Result<Value, String> {
    let request: CroicRequest = read(payload)?;
    let returned = request.now.returned();
    let mut history: Vec<Value> = request
        .history
        .iter()
        .map(|year| json!({ "period": year.period, "croic": shown(year.returned(), 4) }))
        .collect();
    let mut missing = Vec::new();
    for name in &request.periods {
        if !request.history.iter().any(|year| year.period == *name) {
            history.push(json!({ "period": name, "croic": null }));
            missing.push(format!("history: {name}"));
        }
    }
    let before = request.history.len().min(AVERAGE_OVER - 1);
    let years = request.history[request.history.len() - before..].iter();
    let average = mean(years.map(CashYear::returned).chain([returned.clone()]));
    let average = average.filter(|_| before > 0);

    let rating = returned.as_ref().map(|part| {
        if *part > hundredths(15) {
            "excellent"
        } else {
            band(Some(part), [10, 5], ["good", "fair", "poor"]).unwrap_or_default()
        }
    });
    let beside = returned
        .as_ref()
        .zip(request.industry_benchmark.as_ref())
        .map(|(own, industry)| match own.cmp(industry) {
            std::cmp::Ordering::Greater => "outperforming",
            std::cmp::Ordering::Equal => "in line",
            std::cmp::Ordering::Less => "underperforming",
        });
    let recommendations: &[&str] = match rating {
        None => &[],
        Some("excellent" | "good") => &[
            "Maintain high CROIC through disciplined capital allocation",
            "Reinvest in high-return projects",
            "Return excess cash to shareholders if limited opportunities",
        ],
        Some(_) => &[
            "Improve operational efficiency to boost FCF",
            "Review capital structure",
            "Divest underperforming assets",
        ],
    };
    Ok(json!({
        "company_id": request.company_id,
        "current_croic": {
            "free_cash_flow": as_sent(&request.now.free()),
            "invested_capital": as_sent(&request.now.invested()),
            "cash_return_on_invested_capital": shown(returned, 4),
            "years_in_average": average.as_ref().map(|_| before + 1),
            "croic_5_year_avg": shown(average, 4),
            "capital_efficiency_rating": rating,
        },
        "historical_croic": history,
        "industry_benchmark": shown(request.industry_benchmark, 4),
        "croic_vs_industry": beside,
        "missing_figures": missing,
        "recommendations": recommendations,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct EvaRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    ebit: Money,
    tax_rate: Money,
    total_assets: Money,
    current_liabilities: Money,
    debt: Money,
    equity: Money,
    cost_of_debt: Money,
    cost_of_equity: Money,
    #[serde(default)]
    previous_eva: Option<Money>,
    #[serde(default)]
    segment_shares: Map<String, Value>,
}

/// What is left of the profit after tax once the capital that made it has been paid for.
///
/// - the capital costs what its lenders and its owners ask, each for their part. Interest saves tax;
/// - it is improving or declining beside `previous_eva`, and null when that was not sent;
/// - `segment_shares` has the part each segment has in it, and the parts have to be one together.
///
/// Until 2026-12-26 a company was improving whenever it made anything at all, and 70% of it always came from its core, 20% from
/// growth and 10% from elsewhere.
pub fn eva_from_json(payload: &Value) -> Result<Value, String> {
    let request: EvaRequest = read(payload)?;
    from_zero_to(&request.tax_rate, 1, "tax_rate")?;
    not_below_zero(&request.debt, "debt")?;
    not_below_zero(&request.equity, "equity")?;
    let capital = request.debt.plus(&request.equity);
    above_zero(&capital, "debt and equity together")?;
    let one = Money::from_i64(1);
    let kept = one.minus(&request.tax_rate);
    // the capital is divided by once, at the end
    let asked = request
        .debt
        .times(&request.cost_of_debt)
        .times(&kept)
        .plus(&request.equity.times(&request.cost_of_equity));
    let invested = request.total_assets.minus(&request.current_liabilities);
    let after_tax = request.ebit.times(&kept);
    let charge = invested.times(&asked).over(&capital);
    let made = after_tax.minus(&charge);

    let shares = Lines::of(&request.segment_shares);
    let (mut all, mut segments) = (Money::zero(), Map::new());
    for name in request.segment_shares.keys() {
        let part = shares.read(name)?.unwrap_or_default();
        all = all.plus(&part);
        segments.insert(name.clone(), text(&made.times(&part), 2));
    }
    if !segments.is_empty() && all != one {
        return Err(format!(
            "segment_shares come to {} and have to be 1",
            all.to_every_place()
        ));
    }
    let momentum = request
        .previous_eva
        .as_ref()
        .map(|before| match made.cmp(before) {
            std::cmp::Ordering::Greater => "improving",
            std::cmp::Ordering::Equal => "stable",
            std::cmp::Ordering::Less => "declining",
        });
    let created = made > Money::zero();
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "eva_metrics": {
            "invested_capital": as_sent(&invested),
            "weighted_average_cost_of_capital": text(&asked.over(&capital), 4),
            "net_operating_profit_after_tax": text(&after_tax, 2),
            "capital_charge": text(&charge, 2),
            "economic_value_added": text(&made, 2),
            "value_creation_index": shown(over(Some(&after_tax), Some(&charge)), 2),
        },
        "eva_by_segment": (!segments.is_empty()).then_some(segments),
        "eva_momentum": momentum,
        "wealth_created": created,
        "recommendations": if created {
            ["Continue value-creating investments", "Monitor WACC changes", "Consider share buybacks if excess capital"]
        } else {
            [
                "Focus on capital efficiency to improve EVA",
                "Review underperforming business segments",
                "Optimize working capital management",
            ]
        },
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct AntiDilutive {
    #[serde(default)]
    anti_dilutive_shares: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct ShareOption {
    #[serde(default)]
    id: String,
    #[serde(default)]
    option_id: String,
    number_of_options: Money,
    exercise_price: Money,
    average_market_price: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct EpsRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    net_profit_attributable: Money,
    weighted_average_shares: Money,
    #[serde(default)]
    discontinued_operations_profit: Money,
    #[serde(default)]
    potential_dilutive_shares: Vec<ShareOption>,
    #[serde(default)]
    anti_dilutive_items: Vec<AntiDilutive>,
}

/// The profit for each share, and what it would be if those who may buy shares did.
///
/// - an option adds the shares it gives for nothing: with the price paid, the company buys back as many as it can at the market
///   price, and the rest is new. Whole shares only, and only when the market pays more than the option asks;
/// - a loss from what goes on is never made smaller by more shares, so with one the diluted figure is the basic one;
/// - what would raise the profit for each share is left out and is only shown.
///
/// Until 2026-12-26 the shares that were left out were taken off those that were counted, and options made a loss for each share
/// smaller.
pub fn eps_from_json(payload: &Value) -> Result<Value, String> {
    let request: EpsRequest = read(payload)?;
    let (profit, shares) = (
        &request.net_profit_attributable,
        &request.weighted_average_shares,
    );
    not_below_zero(shares, "weighted_average_shares")?;
    let going_on = profit.minus(&request.discontinued_operations_profit);
    let mut added = Money::zero();
    let mut options = Vec::new();
    for option in &request.potential_dilutive_shares {
        let (price, market) = (&option.exercise_price, &option.average_market_price);
        not_below_zero(&option.number_of_options, "number_of_options")?;
        not_below_zero(price, "exercise_price")?;
        if market <= price {
            continue;
        }
        let free = option
            .number_of_options
            .times(&market.minus(price))
            .over(market)
            .truncate();
        added = added.plus(&free);
        options.push(json!({
            "option_id": if option.option_id.is_empty() { &option.id } else { &option.option_id },
            "number_of_options": whole(&option.number_of_options),
            "exercise_price": as_sent(price),
            "average_market_price": as_sent(market),
            "dilution_effect": whole(&free),
        }));
    }
    if going_on.is_negative() {
        added = Money::zero();
    }
    let diluted = shares.plus(&added);
    let left_out = Money::sum(
        request
            .anti_dilutive_items
            .iter()
            .map(|item| &item.anti_dilutive_shares),
    );
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "basic_eps": shown(over(Some(profit), Some(shares)), 4),
        "diluted_eps": shown(over(Some(profit), Some(&diluted)), 4),
        "eps_from_continuing_operations": shown(over(Some(&going_on), Some(shares)), 4),
        "weighted_average_shares": whole(shares),
        "diluted_shares": whole(&diluted),
        "dilutive_effect": whole(&added),
        "anti_dilutive_effect": whole(&left_out.abs()),
        "potential_dilutive_instruments": options,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The payload with some of its fields changed.
    fn with(mut payload: Value, changes: Value) -> Value {
        for (name, value) in changes.as_object().unwrap() {
            payload[name] = value.clone();
        }
        payload
    }

    fn company() -> Value {
        json!({ "company_id": "c1", "period": "2026", "revenue": 1_000_000, "net_income": 120_000, "ebt": 160_000,
                "ebit": 200_000, "total_assets": 800_000, "total_equity": 400_000 })
    }

    #[test]
    fn the_return_on_the_equity_taken_apart() {
        let out = du_pont_from_json(&with(company(), json!({ "industry_avg_roe": 15 }))).unwrap();
        assert_eq!(
            out["five_factor_breakdown"],
            json!({ "tax_burden": "0.7500", "interest_burden": "0.8000", "operating_margin": "0.2000",
                    "asset_turnover": "1.2500", "financial_leverage": "2.0000", "calculated_roe": "0.3000" })
        );
        assert_eq!(out["three_factor_breakdown"]["calculated_roe"], "0.3000");
        assert_eq!(
            out["peer_comparison"],
            json!({ "industry_avg_roe": "15.00", "company_roe": "30.00", "vs_industry": "15.00" })
        );
        assert_eq!(
            out["conclusions"],
            json!({ "profitability": "Strong", "efficiency": "Moderate", "leverage": "Moderate" })
        );
        assert_eq!(out["roe_contribution"]["tax_efficiency"], "75.00");
    }

    #[test]
    fn a_factor_of_nothing_is_no_factor() {
        let out = du_pont_from_json(&with(company(), json!({ "revenue": 0, "ebt": 0 }))).unwrap();
        assert!(out["du_pont_metrics"]["net_profit_margin"].is_null());
        assert!(out["du_pont_metrics"]["return_on_equity"].is_null());
        assert!(out["conclusions"]["profitability"].is_null());
        assert!(out["peer_comparison"]["industry_avg_roe"].is_null());
        assert!(out["peer_comparison"]["vs_industry"].is_null());
    }

    fn turning() -> Value {
        json!({ "revenue": 900_000, "cost_of_goods_sold": 600_000, "total_assets": 500_000, "fixed_assets": 200_000,
                "current_assets": 300_000, "current_liabilities": 150_000, "accounts_receivable": 120_000,
                "inventory": 90_000, "accounts_payable": 80_000 })
    }

    #[test]
    fn how_hard_the_assets_work() {
        let out = asset_turnover_from_json(&turning()).unwrap();
        // 48.67 and 54.75 less 48.67, cut to whole days
        assert_eq!(
            out["turnover_metrics"],
            json!({ "total_asset_turnover": "1.80", "fixed_asset_turnover": "4.50", "working_capital_turnover": "6.00",
                    "receivables_turnover": "7.50", "inventory_turnover": "6.67", "payables_turnover": "7.50",
                    "cash_conversion_cycle": 54 })
        );
        assert_eq!(out["efficiency_assessment"], "efficient");
        assert_eq!(out["industry_benchmark"], json!({}));
        assert_eq!(
            out["improvement_areas"],
            json!(["Asset utilization is in line with expectations"])
        );
        let industry =
            json!({ "industry_benchmark": { "total_asset_turnover": 2, "inventory_turnover": 6 } });
        let out = asset_turnover_from_json(&with(turning(), industry)).unwrap();
        assert_eq!(
            out["improvement_areas"],
            json!(["Total asset utilization below industry average"])
        );
        let out = asset_turnover_from_json(&with(turning(), json!({ "total_assets": 0 }))).unwrap();
        assert!(out["efficiency_assessment"].is_null());
    }

    fn cash(period: &str, flow: i64) -> Value {
        json!({ "period": period, "operating_cash_flow": flow, "capital_expenditures": 10, "total_assets": 1_100,
                "current_liabilities": 100 })
    }

    #[test]
    fn an_earlier_year_returns_what_it_returned() {
        let history: Vec<Value> = [
            ("2021", 910),
            ("2022", 60),
            ("2023", 70),
            ("2024", 80),
            ("2025", 90),
        ]
        .map(|(year, flow)| cash(year, flow))
        .to_vec();
        let asked = with(
            cash("2026", 130),
            json!({ "history": history, "industry_benchmark": "0.12" }),
        );
        let out = croic_from_json(&asked).unwrap();
        assert_eq!(
            out["historical_croic"][4],
            json!({ "period": "2025", "croic": "0.0800" })
        );
        // 5, 6, 7, 8 and 12 hundredths; 2021 is too long ago
        assert_eq!(out["current_croic"]["croic_5_year_avg"], "0.0760");
        assert_eq!(out["current_croic"]["years_in_average"], 5);
        assert_eq!(out["current_croic"]["capital_efficiency_rating"], "good");
        assert_eq!(out["croic_vs_industry"], "in line");
        let more = with(asked, json!({ "industry_benchmark": "0.1199" }));
        assert_eq!(
            croic_from_json(&more).unwrap()["croic_vs_industry"],
            "outperforming"
        );
    }

    #[test]
    fn a_year_without_figures_has_no_return() {
        let asked = with(
            cash("2026", 60),
            json!({ "periods": ["2024", "2025"], "history": [cash("2025", 40)] }),
        );
        let out = croic_from_json(&asked).unwrap();
        assert_eq!(
            out["historical_croic"],
            json!([{ "period": "2025", "croic": "0.0300" }, { "period": "2024", "croic": null }])
        );
        assert_eq!(out["missing_figures"], json!(["history: 2024"]));
        assert_eq!(out["current_croic"]["capital_efficiency_rating"], "poor");
        assert!(out["croic_vs_industry"].is_null());
        let out = croic_from_json(&cash("2026", 60)).unwrap();
        assert!(out["current_croic"]["croic_5_year_avg"].is_null());
        assert_eq!(out["historical_croic"], json!([]));
        let none = with(cash("2026", 60), json!({ "total_assets": 100 }));
        let out = croic_from_json(&none).unwrap();
        assert!(out["current_croic"]["cash_return_on_invested_capital"].is_null());
        assert_eq!(out["recommendations"], json!([]));
    }

    fn capital() -> Value {
        json!({ "ebit": 900_000, "tax_rate": 0.25, "total_assets": 5_000_000, "current_liabilities": 1_000_000,
                "debt": 2_000_000, "equity": 3_000_000, "cost_of_debt": 0.06, "cost_of_equity": 0.12 })
    }

    #[test]
    fn what_is_made_above_the_cost_of_capital() {
        let out = eva_from_json(&capital()).unwrap();
        assert_eq!(
            out["eva_metrics"],
            json!({ "invested_capital": "4000000.00", "weighted_average_cost_of_capital": "0.0900",
                    "net_operating_profit_after_tax": "675000.00", "capital_charge": "360000.00",
                    "economic_value_added": "315000.00", "value_creation_index": "1.88" })
        );
        assert!(out["eva_by_segment"].is_null());
        assert!(out["eva_momentum"].is_null());
        assert_eq!(out["wealth_created"], true);
        let more =
            json!({ "previous_eva": 400_000, "segment_shares": { "shops": 0.6, "online": 0.4 } });
        let out = eva_from_json(&with(capital(), more)).unwrap();
        assert_eq!(out["eva_momentum"], "declining");
        assert_eq!(
            out["eva_by_segment"],
            json!({ "shops": "189000.00", "online": "126000.00" })
        );
    }

    #[test]
    fn capital_and_parts_that_cannot_be_right_are_refused() {
        let refused = |changes: Value| eva_from_json(&with(capital(), changes)).unwrap_err();
        assert!(refused(json!({ "segment_shares": { "shops": 0.6 } })).contains("0.6"));
        assert!(refused(json!({ "debt": 0, "equity": 0 })).contains("debt and equity"));
        assert!(refused(json!({ "tax_rate": 25 })).contains("tax_rate"));
        assert!(refused(json!({ "ebit": "good" })).contains("invalid request"));
    }

    fn shares() -> Value {
        json!({ "net_profit_attributable": 1_000, "weighted_average_shares": 1_000,
                "potential_dilutive_shares": [
                    { "option_id": "o1", "number_of_options": 1_000, "exercise_price": 8, "average_market_price": 10 },
                    { "id": "o2", "number_of_options": 1_000, "exercise_price": 12, "average_market_price": 10 }
                ] })
    }

    #[test]
    fn options_make_the_profit_for_each_share_smaller() {
        let out = eps_from_json(&with(
            shares(),
            json!({ "discontinued_operations_profit": 400 }),
        ))
        .unwrap();
        assert_eq!(out["basic_eps"], "1.0000");
        assert_eq!(out["diluted_eps"], "0.8333");
        assert_eq!(out["eps_from_continuing_operations"], "0.6000");
        assert_eq!(
            (&out["dilutive_effect"], &out["diluted_shares"]),
            (&json!(200), &json!(1200))
        );
        assert_eq!(
            out["potential_dilutive_instruments"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn what_would_raise_the_profit_for_each_share_is_left_out() {
        let kept = with(
            shares(),
            json!({ "anti_dilutive_items": [{ "anti_dilutive_shares": 150 }] }),
        );
        let out = eps_from_json(&kept).unwrap();
        assert_eq!(out["dilutive_effect"], 200);
        assert_eq!(out["anti_dilutive_effect"], 150);
        let out = eps_from_json(&with(
            shares(),
            json!({ "net_profit_attributable": -1_000 }),
        ))
        .unwrap();
        assert_eq!(
            (&out["basic_eps"], &out["diluted_eps"]),
            (&json!("-1.0000"), &json!("-1.0000"))
        );
        assert_eq!(out["dilutive_effect"], 0);
        let out = eps_from_json(&with(shares(), json!({ "weighted_average_shares": 0 }))).unwrap();
        assert!(out["basic_eps"].is_null());
        let many = with(
            shares(),
            json!({ "weighted_average_shares": "12345678901234567890" }),
        );
        assert_eq!(
            eps_from_json(&many).unwrap()["weighted_average_shares"],
            "12345678901234567890"
        );
    }
}
