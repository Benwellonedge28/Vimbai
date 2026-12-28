//! What the market pays above what was put into a company, and how fast it can grow from its own profit.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    as_sent, hundredths, not_below_zero, percent, ratio, read, text, text_or_null,
};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct MarketRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    share_price: Money,
    shares_outstanding: Money,
    total_assets: Money,
    current_liabilities: Money,
    equity: Money,
    intangibles_book_value: Money,
}

/// The price of all the shares, less the capital in the company.
///
/// The signal is `buy` above one and a half times the capital, `hold` above once, and `sell` below. It compares two figures and
/// is no advice. Without capital there is nothing to compare with, and it is null.
pub fn market_value_added_from_json(payload: &Value) -> Result<Value, String> {
    let request: MarketRequest = read(payload)?;
    let market = request.share_price.times(&request.shares_outstanding);
    let capital = request.total_assets.minus(&request.current_liabilities);
    let added = market.minus(&capital);
    let positive = |amount: &Money| *amount > Money::zero();
    let times = ratio(&market, &capital).filter(|_| positive(&capital));
    let signal = times.as_ref().map(|times| {
        if *times > hundredths(150) {
            "buy"
        } else if *times > Money::from_i64(1) {
            "hold"
        } else {
            "sell"
        }
    });
    let premium = positive(&added);
    let advice = if premium {
        [
            "Market values company at a premium - growth expectations high",
            "Focus on sustaining intangible value creation",
            "Communicate value drivers to market",
        ]
    } else {
        [
            "Market perceives value destruction",
            "Review strategic direction and operational efficiency",
            "Consider restructuring to unlock shareholder value",
        ]
    };
    let to_book = ratio(&market, &request.equity).filter(|_| positive(&request.equity));
    let q = ratio(
        &market.plus(&request.intangibles_book_value),
        &request.total_assets,
    )
    .filter(|_| positive(&request.total_assets));
    let part = percent(&added, &capital).filter(|_| positive(&capital));
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "mva_metrics": {
            "market_capitalization": text(&market, 2),
            "invested_capital": as_sent(&capital),
            "market_value_added": text(&added, 2),
            "mva_ratio": text_or_null(times.as_ref(), 4),
            "market_to_book_ratio": text_or_null(to_book.as_ref(), 4),
            "q_ratio": text_or_null(q.as_ref(), 4),
        },
        "shareholder_value_analysis": {
            "value_created_for_shareholders": text(&added, 2),
            "return_on_market_value": text_or_null(part.as_ref(), 2),
            "intangible_value_recognized": text(&market.minus(&request.equity), 2),
        },
        "premium_discount": if premium { "premium" } else { "discount" },
        "investment_signal": signal,
        "recommendations": advice,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct GrowthRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    net_income: Money,
    total_equity: Money,
    dividends_paid: Money,
    target_debt_to_equity: Money,
    actual_debt_to_equity: Money,
}

/// How fast a company can grow without new money from its owners.
///
/// - the internal growth is the profit that was kept, over the equity;
/// - the sustainable growth borrows along with it, so it is that much times one and the debt to equity the company aims at;
/// - the achievable growth is the part of that which the debt it already has allows, and never more than all of it. A company that
///   aims at no debt grows at the internal rate;
/// - without equity there is no growth rate, and a loss has no part that was paid out or kept.
pub fn sustainable_growth_from_json(payload: &Value) -> Result<Value, String> {
    let request: GrowthRequest = read(payload)?;
    not_below_zero(&request.target_debt_to_equity, "target_debt_to_equity")?;
    not_below_zero(&request.actual_debt_to_equity, "actual_debt_to_equity")?;
    let (income, equity) = (&request.net_income, &request.total_equity);
    let kept = income.minus(&request.dividends_paid);
    let of_equity = |part: &Money| ratio(part, equity).filter(|_| *equity > Money::zero());
    let of_income = |part: &Money| ratio(part, income).filter(|_| *income > Money::zero());

    let internal = of_equity(&kept);
    let (target, actual) = (
        &request.target_debt_to_equity,
        &request.actual_debt_to_equity,
    );
    let sustainable = internal
        .as_ref()
        .map(|rate| rate.times(&Money::from_i64(1).plus(target)));
    let achievable = if actual < target {
        sustainable
            .as_ref()
            .map(|rate| rate.times(actual).over(target))
    } else if target.is_zero() {
        internal.clone()
    } else {
        sustainable.clone()
    };
    let assessment = achievable.as_ref().map(|rate| {
        if *rate > hundredths(20) {
            "aggressive"
        } else if *rate > hundredths(10) {
            "moderate"
        } else {
            "conservative"
        }
    });
    let four = |rate: Option<&Money>| text_or_null(rate, 4);
    let hundred = |rate: Option<&Money>| {
        text_or_null(
            rate.map(|rate| rate.times(&Money::from_i64(100))).as_ref(),
            2,
        )
    };
    let [internal, sustainable, achievable] =
        [&internal, &sustainable, &achievable].map(Option::as_ref);
    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "growth_metrics": {
            "return_on_equity": four(of_equity(income).as_ref()),
            "dividend_payout_ratio": four(of_income(&request.dividends_paid).as_ref()),
            "retention_ratio": four(of_income(&kept).as_ref()),
            "internal_growth_rate": four(internal),
            "sustainable_growth_rate": four(sustainable),
            "achievable_growth_rate": four(achievable),
        },
        "growth_comparison": {
            "internal_growth": hundred(internal),
            "sustainable_growth": hundred(sustainable),
            "achievable_growth": hundred(achievable),
        },
        "growth_assessment": assessment,
        "recommendations": [
            if assessment == Some("moderate") {
                "Growth strategy aligns with sustainable capacity"
            } else {
                "Consider adjusting growth targets"
            },
            "Monitor ROE sustainability",
            "Balance dividend policy with growth investments",
        ],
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

    fn market() -> Value {
        json!({ "company_id": "c1", "period": "2026", "share_price": 12, "shares_outstanding": 1_000_000,
                "total_assets": 8_000_000, "current_liabilities": 2_000_000, "equity": 5_000_000,
                "intangibles_book_value": 500_000 })
    }

    #[test]
    fn what_the_market_pays_above_the_capital() {
        let out = market_value_added_from_json(&market()).unwrap();
        assert_eq!(
            out["mva_metrics"],
            json!({ "market_capitalization": "12000000.00", "invested_capital": "6000000.00",
                    "market_value_added": "6000000.00", "mva_ratio": "2.0000", "market_to_book_ratio": "2.4000",
                    "q_ratio": "1.5625" })
        );
        assert_eq!(
            out["shareholder_value_analysis"]["return_on_market_value"],
            "100.00"
        );
        assert_eq!(
            (&out["premium_discount"], &out["investment_signal"]),
            (&json!("premium"), &json!("buy"))
        );
        let signal = |price: &str| {
            market_value_added_from_json(&with(market(), json!({ "share_price": price }))).unwrap()
                ["investment_signal"]
                .clone()
        };
        assert_eq!(
            (signal("9"), signal("9.01"), signal("6")),
            (json!("hold"), json!("buy"), json!("sell"))
        );
    }

    #[test]
    fn without_capital_there_is_no_signal() {
        let none = json!({ "total_assets": 0, "current_liabilities": 0, "equity": 0 });
        let out = market_value_added_from_json(&with(market(), none)).unwrap();
        assert!(out["mva_metrics"]["mva_ratio"].is_null());
        assert!(out["mva_metrics"]["market_to_book_ratio"].is_null());
        assert!(out["mva_metrics"]["q_ratio"].is_null());
        assert!(out["investment_signal"].is_null());
        assert_eq!(out["mva_metrics"]["market_value_added"], "12000000.00");
        assert!(
            market_value_added_from_json(&with(market(), json!({ "share_price": null }))).is_err()
        );
    }

    fn growing() -> Value {
        json!({ "net_income": 16, "total_equity": 100, "dividends_paid": "4.8", "target_debt_to_equity": 0.5,
                "actual_debt_to_equity": 0.4 })
    }

    #[test]
    fn how_fast_a_company_can_grow() {
        let out = sustainable_growth_from_json(&growing()).unwrap();
        assert_eq!(
            out["growth_metrics"],
            json!({ "return_on_equity": "0.1600", "dividend_payout_ratio": "0.3000", "retention_ratio": "0.7000",
                    "internal_growth_rate": "0.1120", "sustainable_growth_rate": "0.1680",
                    "achievable_growth_rate": "0.1344" })
        );
        assert_eq!(out["growth_comparison"]["achievable_growth"], "13.44");
        assert_eq!(out["growth_assessment"], "moderate");
        let more =
            sustainable_growth_from_json(&with(growing(), json!({ "actual_debt_to_equity": 3 })))
                .unwrap();
        assert_eq!(more["growth_metrics"]["achievable_growth_rate"], "0.1680");
        let none =
            sustainable_growth_from_json(&with(growing(), json!({ "target_debt_to_equity": 0 })))
                .unwrap();
        assert_eq!(none["growth_metrics"]["achievable_growth_rate"], "0.1120");
    }

    #[test]
    fn a_loss_keeps_no_part_and_no_equity_has_no_growth() {
        let loss = sustainable_growth_from_json(&with(
            growing(),
            json!({ "net_income": -10, "dividends_paid": 0 }),
        ))
        .unwrap();
        assert!(loss["growth_metrics"]["retention_ratio"].is_null());
        assert_eq!(loss["growth_metrics"]["internal_growth_rate"], "-0.1000");
        assert_eq!(loss["growth_assessment"], "conservative");
        let none =
            sustainable_growth_from_json(&with(growing(), json!({ "total_equity": 0 }))).unwrap();
        assert!(none["growth_metrics"]["return_on_equity"].is_null());
        assert!(none["growth_assessment"].is_null());
    }
}
