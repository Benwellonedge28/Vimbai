//! Tests over the whole crate. The longer expected figures are from Python's decimal module.

use serde_json::{json, Value};
use vimbai_common::Money;

use crate::fx_hedging::*;
use crate::fx_rates::*;
use crate::multi_currency::*;
use crate::{
    analytics, cash, derivatives, fx_translation, hedging_analytics, liquidity, operations,
};

fn m(text: &str) -> Money {
    Money::parse(text).expect("an amount")
}

fn exposure(hedge_ratio: &str, forward_rate: &str) -> FxExposureRequest {
    FxExposureRequest {
        company_id: "c1".into(),
        currency: "ZWL".into(),
        exposure_amount: m("1000000"),
        hedge_ratio: m(hedge_ratio),
        spot_rate: m("15.5"),
        forward_rate: m(forward_rate),
    }
}

#[test]
fn fx_hedge_reports_the_loss_as_an_amount() {
    let r = calculate_fx_hedge(&exposure("0.7", "16")).unwrap();
    assert_eq!(r.hedged_amount, m("700000"));
    assert_eq!(r.unhedged_amount, m("300000"));
    // 300,000 * 0.5 / 15.5
    assert_eq!(r.potential_loss_unhedged.round(2), m("9677.42"));
    assert_eq!(r.hedge_cost_estimate, m("1400"));
    assert_eq!(r.forward_rate, m("16"));
}

#[test]
fn fx_hedge_defaults_forward_to_spot_and_needs_a_spot_rate() {
    let mut asked = exposure("1", "0");
    let r = calculate_fx_hedge(&asked).unwrap();
    assert_eq!(r.forward_rate, m("15.5"));
    assert_eq!(r.potential_loss_unhedged, m("0"));
    asked.spot_rate = Money::zero();
    assert_eq!(calculate_fx_hedge(&asked).unwrap_err(), SpotRateNeeded);
}

#[test]
fn a_conversion_takes_the_spread_off_the_rate_that_was_sent() {
    let mut asked = CurrencyConversionRequest {
        company_id: "c1".into(),
        amount: m("1000"),
        from_currency: "EUR".into(),
        to_currency: "USD".into(),
        exchange_rate: m("1.10"),
        conversion_date: None,
    };
    let r = convert_less_spread(&asked, "2026-11-01T00:00:00Z").unwrap();
    assert_eq!(r.spread, m("0.0022"));
    assert_eq!(r.converted_amount, m("1097.8"));
    assert_eq!(r.converted_at, "2026-11-01T00:00:00Z");

    asked.exchange_rate = Money::zero();
    assert!(convert_less_spread(&asked, "").is_err());
    asked.to_currency = "EUR".into();
    let same = convert_less_spread(&asked, "").unwrap();
    assert_eq!(same.converted_amount, m("1000"));
}

#[test]
fn a_transaction_is_worked_out_in_the_companys_own_currency() {
    let mut asked = TransactionRequest {
        transaction_id: "TX1".into(),
        amount: m("2500"),
        currency: "GBP".into(),
        transaction_type: "sale".into(),
        functional_currency: "USD".into(),
        exchange_rate: m("1.25"),
        ..Default::default()
    };
    let r = process_transaction(&asked).unwrap();
    assert_eq!(r.amount_in_functional, m("3125"));
    assert_eq!(r.exchange_rate_used, m("1.25"));
    assert_eq!(r.fx_gain_loss, m("0"), "it is not paid yet");
    assert_eq!(r.booking_status, "calculated");

    // paid when a pound was worth more: a gain on a sale, a loss on a purchase
    asked.settlement_rate = Some(m("1.27"));
    assert_eq!(process_transaction(&asked).unwrap().fx_gain_loss, m("50"));
    asked.transaction_type = "purchase".into();
    assert_eq!(process_transaction(&asked).unwrap().fx_gain_loss, m("-50"));
    asked.transaction_type = "transfer".into();
    assert!(process_transaction(&asked).is_err());

    asked.currency = "USD".into();
    let own = process_transaction(&asked).unwrap();
    assert_eq!(own.amount_in_functional, m("2500"));
    assert_eq!(own.fx_gain_loss, m("0"));
}

#[test]
fn a_transaction_without_a_rate_or_a_currency_is_refused() {
    let mut asked = TransactionRequest {
        amount: m("2500"),
        currency: "GBP".into(),
        functional_currency: "USD".into(),
        ..Default::default()
    };
    assert!(process_transaction(&asked).is_err());
    asked.exchange_rate = m("1.25");
    asked.functional_currency = String::new();
    assert!(process_transaction(&asked).is_err());
}

#[test]
fn a_hedge_is_worked_out_from_the_rates_that_were_sent() {
    let mut asked = HedgeRequest {
        exposure_amount: m("200000"),
        currency_pair: "EURUSD".into(),
        hedge_type: "option".into(),
        notional: m("150000"),
        strike_rate: m("1.08"),
        premium_rate: Some(m("0.02")),
        market_rate: Some(m("1.05")),
        hedge_value_change: Some(m("4500")),
        exposure_value_change: Some(m("-6000")),
        ..Default::default()
    };
    let r = create_hedge(&asked, "HEDGE-1").unwrap();
    assert_eq!(r.hedge_id, "HEDGE-1");
    assert_eq!(r.premium, Some(m("3000")));
    assert_eq!(r.effectiveness_ratio, Some(m("0.75")));
    // the right to sell 150,000 at 1.08 while the market gives 1.05
    assert_eq!(r.mark_to_market, Some(m("4500")));

    // money that has to be paid is hedged the other way round: the option is worth nothing, a forward has lost
    asked.exposure_amount = m("-200000");
    let worth = |asked: &HedgeRequest| create_hedge(asked, "").unwrap().mark_to_market;
    assert_eq!(worth(&asked), Some(m("0")));
    asked.hedge_type = "forward".into();
    assert_eq!(worth(&asked), Some(m("-4500")));
}

#[test]
fn a_hedge_figure_nobody_can_work_out_is_null() {
    let mut asked = HedgeRequest {
        exposure_amount: m("200000"),
        notional: m("150000"),
        strike_rate: m("1.08"),
        ..Default::default()
    };
    let answer = serde_json::to_value(create_hedge(&asked, "").unwrap()).unwrap();
    for figure in ["premium", "effectiveness_ratio", "mark_to_market"] {
        assert!(answer[figure].is_null(), "{figure}");
    }
    asked.strike_rate = Money::zero();
    assert!(create_hedge(&asked, "").is_err());
}

// ------------------------------------------------------- rates

fn book(more: Value) -> RateBook {
    let mut rates = json!([
        { "from_currency": "EUR", "to_currency": "USD", "rate": "1.08", "effective_date": "2026-01-01" },
        { "from_currency": "USD", "to_currency": "ZWL", "rate": "15.5", "effective_date": "2026-01-01" },
        { "from_currency": "GBP", "to_currency": "USD", "rate": "1.27", "effective_date": "2026-01-01" },
        { "from_currency": "USD", "to_currency": "JPY", "rate": "149.55", "effective_date": "2026-01-01" },
    ]);
    let all = rates.as_array_mut().unwrap();
    all.extend(more.as_array().unwrap().iter().cloned());
    let currency = |code: &str, symbol: &str, places: u32| json!({ "code": code, "name": code, "symbol": symbol, "decimal_places": places, "is_active": true });
    let currencies = [
        currency("USD", "$", 2),
        currency("EUR", "€", 2),
        currency("ZWL", "Z$", 2),
        currency("JPY", "¥", 0),
    ];
    serde_json::from_value(json!({ "rates": rates, "currencies": currencies })).unwrap()
}

#[test]
fn a_rate_is_found_directly_turned_round_or_through_the_dollar() {
    let b = book(json!([]));
    assert_eq!(b.get_rate("EUR", "USD", "").unwrap(), m("1.08"));
    let turned = b.get_rate("USD", "EUR", "").unwrap();
    assert_eq!(turned.to_fixed(20), "0.92592592592592592593");
    assert_eq!(b.get_rate("EUR", "ZWL", "").unwrap(), m("16.74"));
    assert_eq!(b.get_rate("GBP", "ZWL", "").unwrap(), m("19.685"));
    assert_eq!(b.get_rate("USD", "USD", "").unwrap(), m("1"));
    let missing = b.get_rate("CHF", "EUR", "").unwrap_err();
    assert!(missing.to_string().contains("No exchange rate found"));
}

#[test]
fn a_conversion_is_rounded_once_to_the_places_of_the_second_currency() {
    let b = book(json!([]));
    let got = |from: &str, to: &str, amount: &str| {
        b.convert(from, to, &m(amount), "")
            .unwrap()
            .converted_amount
    };
    assert_eq!(got("EUR", "USD", "1000"), m("1080"));
    assert_eq!(got("USD", "EUR", "1000"), m("925.93"));
    assert_eq!(got("GBP", "ZWL", "2500.555"), m("49223.43"));
    assert_eq!(got("USD", "JPY", "10"), m("1496"));
    // there and back through a rate without an end keeps the amount
    assert_eq!(got("EUR", "EUR", "0.10"), m("0.10"));
    assert_eq!(
        got("EUR", "USD", "123456789012345678901234.50"),
        m("133333332133333333213333.26")
    );
}

#[test]
fn the_rate_of_the_day_counts() {
    let newer = json!([
        { "from_currency": "EUR", "to_currency": "USD", "rate": "1.15", "effective_date": "2027-06-01" },
        { "from_currency": "EUR", "to_currency": "USD", "rate": "1.10", "effective_date": "2026-06-01" },
    ]);
    let b = book(newer);
    let on = |day: &str| b.get_rate("EUR", "USD", day);
    assert_eq!(on("").unwrap(), m("1.15"));
    assert_eq!(on("2026-05-31").unwrap(), m("1.08"));
    assert_eq!(on("2026-06-01").unwrap(), m("1.10"));
    assert!(on("2020-01-01").is_err());
}

#[test]
fn a_rate_of_zero_is_refused() {
    let zero = json!([{ "from_currency": "USD", "to_currency": "CHF", "rate": "0", "effective_date": "2026-01-01" }]);
    let why = book(zero).get_rate("CHF", "USD", "").unwrap_err();
    assert!(why.to_string().contains("above zero"));
}

#[test]
fn the_way_through_the_dollar_is_advised_when_it_gives_more() {
    let direct = |rate: &str| {
        let more = json!([{ "from_currency": "EUR", "to_currency": "ZWL", "rate": rate, "effective_date": "2026-01-01" }]);
        triangulate(&book(more), "EUR", "ZWL", &m("1000")).unwrap()
    };
    let better = direct("16");
    assert_eq!(better.direct_conversion.converted_amount, m("16000"));
    assert_eq!(
        better.cross_conversion.unwrap().converted_amount,
        m("16740")
    );
    assert_eq!(better.difference, Some(m("740")));
    assert_eq!(better.potential_savings_percent, Some(m("4.625")));
    assert_eq!(better.recommendation, "Use cross-rate");
    let worse = direct("17");
    assert_eq!(worse.difference, Some(m("-260")));
    assert_eq!(worse.recommendation, "Use direct rate");

    let dollars = triangulate(&book(json!([])), "EUR", "USD", &m("1000")).unwrap();
    assert!(dollars.cross_conversion.is_none());
    assert_eq!(
        dollars.recommendation,
        "No triangulation needed (same base currency)"
    );
}

#[test]
fn a_currency_missing_from_the_list_has_its_own_places_and_an_unknown_one_is_refused() {
    let rate = |to: &str| ExchangeRate {
        from_currency: "USD".into(),
        to_currency: to.into(),
        rate: m("2"),
        effective_date: "2026-01-01".into(),
    };
    let book = RateBook::new(vec![rate("KWD"), rate("QQQ")], Vec::new());
    let dinars = book
        .convert("USD", "KWD", &m("0.6172"), "")
        .expect("a rate");
    assert_eq!(dinars.converted_amount, m("1.234"));
    let why = book
        .convert("USD", "QQQ", &m("1"), "")
        .expect_err("nobody knows it");
    assert_eq!(why, CurrencyError::UnknownPlaces { code: "QQQ".into() });
    assert_eq!(book.format_amount("QQQ", &m("1.23456")), "1.23456");
}

#[test]
fn an_amount_is_written_with_its_symbol_and_every_digit() {
    let b = book(json!([]));
    assert_eq!(b.format_amount("USD", &m("1234567.891")), "$1,234,567.89");
    assert_eq!(b.format_amount("ZWL", &m("-4500")), "Z$-4,500.00");
    assert_eq!(b.format_amount("JPY", &m("1234.6")), "¥1,235");
    assert_eq!(b.format_amount("EUR", &m("12")), "€12.00");
    let long = b.format_amount("USD", &m("123456789012345678901234.5"));
    assert_eq!(long, "$123,456,789,012,345,678,901,234.50");
}

#[test]
fn the_lines_of_a_transaction_are_added_up_in_the_base_currency() {
    let b = book(json!([]));
    let line = |currency: &str, amount: &str| TransactionLine {
        currency: currency.into(),
        amount: m(amount),
        ..Default::default()
    };
    let lines = [line("EUR", "1000"), line("zwl", "15500"), line("", "250")];
    let out = validate_multi_currency_transaction(&b, "usd", &lines).unwrap();
    assert_eq!(out.total_in_base, m("2330"));
    assert_eq!(out.line_count, 3);
    assert_eq!(out.lines[1].original_currency, "ZWL");
    assert_eq!(out.lines[2].converted_amount, m("250"));
    let why = validate_multi_currency_transaction(&b, "CHF", &lines).unwrap_err();
    assert_eq!(why.to_string(), "Base currency CHF not supported");
}

// ------------------------------------------------------- translation

#[test]
fn a_foreign_company_is_translated_by_ias_21() {
    let out = fx_translation::from_json(&json!({
        "company_id": "c1", "subsidiary": "Harare Ops", "functional_currency": "USD",
        "presentation_currency": "ZWL", "closing_rate": "16.2", "avg_rate": "15.8",
        "historical_rate": "14", "goodwill": "80000",
        "net_assets": [
            { "account": "Cash", "amount": "100000", "is_monetary": true },
            { "account": "Inventory", "amount": "250000", "is_monetary": false },
            { "account": "Loan", "amount": "-25000", "is_monetary": true },
        ],
        "income_statement": [
            { "account": "Revenue", "amount": "400000" },
            { "account": "Costs", "amount": "-250000" },
        ],
    }))
    .unwrap();
    // 325,000 of net assets, stock as well, at 16.2
    assert_eq!(out["translated_net_assets"], "5265000.00");
    assert_eq!(out["details"][1]["rate_type"], "closing");
    assert_eq!(out["details"][1]["translated"], "4050000.00");
    // a profit of 150,000 at 15.8
    assert_eq!(out["translated_income"], "2370000.00");
    assert_eq!(out["details"][3]["rate_type"], "average");
    // what there was before, 175,000, was carried at 14
    assert_eq!(out["exchange_differences"], "445000.00");
    // and the goodwill went from 14 to 16.2
    assert_eq!(out["goodwill_translated"], "1296000.00");
    assert_eq!(out["cumulative_translation_adjustment"], "621000.00");
}

// ------------------------------------------------------- hedges

fn hedging(current: &str, target: &str) -> Value {
    json!({
        "company_id": "c1", "current_hedge_ratio": current, "target_hedge_ratio": target, "risk_aversion": 2,
        "exposures": [
            { "currency_pair": "EURUSD", "exposure_amount": "500000", "spot_rate": "0.92", "volatility": "0.08" },
            { "currency_pair": "GBPUSD", "exposure_amount": "300000", "spot_rate": "0.79", "volatility": "0.11" },
        ],
    })
}

#[test]
fn what_is_at_risk_in_each_currency() {
    let out = analyze_from_json(&hedging("0.6", "0.85")).unwrap();
    let euro = &out["exposure_analysis"][0];
    assert_eq!(euro["exposure_usd"], "543478.26");
    assert_eq!(euro["volatility"], "8.00");
    assert_eq!(euro["hedged_amount"], "326086.96");
    assert_eq!(euro["hedge_cost"], "2608.70");
    assert_eq!(euro["var_95"], "71739.13");
    assert_eq!(euro["hedged_var"], "28695.65");
    assert_eq!(euro["var_reduction"], "60.00");
    let all = &out["portfolio_metrics"];
    assert_eq!(all["total_exposure_usd"], "923225.10");
    assert_eq!(all["hedged_value_usd"], "553935.06");
    assert_eq!(all["current_hedge_ratio"], "60.00");
    assert_eq!(all["var_portfolio_95"], "140663.18");
}

#[test]
fn a_hedge_is_made_larger_or_smaller_to_reach_the_target() {
    let less = analyze_from_json(&hedging("0.6", "0.85")).unwrap();
    assert_eq!(less["hedge_recommendations"][0]["action"], "BUY");
    assert_eq!(less["hedge_recommendations"][0]["amount"], "135869.57");
    assert_eq!(
        less["recommendations"][0],
        "Under-hedged - increase hedge ratio to target level"
    );
    let more = analyze_from_json(&hedging("1", "0.75")).unwrap();
    assert_eq!(more["hedge_recommendations"][0]["action"], "SELL");
    assert_eq!(more["hedge_recommendations"][0]["amount"], "135869.57");
    assert_eq!(
        more["recommendations"][0],
        "Over-hedged - reduce hedge ratio to target level"
    );
    let right = analyze_from_json(&hedging("0.85", "0.85")).unwrap();
    assert_eq!(right["hedge_recommendations"], json!([]));
}

#[test]
fn a_large_open_risk_is_named_and_an_exposure_needs_its_rate() {
    let mut asked = hedging("0.5", "0.95");
    asked["exposures"] = json!([{ "currency_pair": "USDZWL", "exposure_amount": "1000000", "spot_rate": "1", "volatility": "0.5" }]);
    let out = analyze_from_json(&asked).unwrap();
    assert_eq!(out["portfolio_metrics"]["hedged_var_95"], "412500.00");
    assert_eq!(
        out["recommendations"][1],
        "VaR exceeds comfort level - consider increasing hedges"
    );
    asked["exposures"][0]["spot_rate"] = json!("0");
    assert!(analyze_from_json(&asked).unwrap_err().contains("USDZWL"));
}

fn futures(exposure: &str, target: &str) -> Value {
    let position = |id: &str, size: &str, entry: &str| {
        json!({ "future_id": id, "contract_month": "2027-03", "position_size": size, "entry_price": entry,
                "current_price": "462", "contract_size": "1000" })
    };
    hedging_analytics::futures_from_json(&json!({
        "company_id": "c1", "spot_exposure": exposure, "target_hedge_ratio": target, "basis_risk": "0.015",
        "positions": [position("ZF1", "100", "450"), position("ZF2", "-50", "455")],
    }))
    .unwrap()
}

#[test]
fn futures_are_measured_against_what_they_cover() {
    let out = futures("200000", "0.8");
    let [bought, sold] = [&out["position_analysis"][0], &out["position_analysis"][1]];
    assert_eq!(bought["contract_value"], "100000.00");
    assert_eq!(bought["unrealized_pnl"], "1200000.00");
    // 12 on a price of 450
    assert_eq!(bought["pnl_percentage"], "2.6667");
    assert_eq!(bought["daily_var"], "1500.00");
    // sold at 455 and now at 462: a loss
    assert_eq!(sold["unrealized_pnl"], "-350000.00");
    assert_eq!(sold["pnl_percentage"], "-1.5385");
    assert_eq!(sold["daily_var"], "750.00");
    assert_eq!(out["hedge_effectiveness"]["current_ratio"], "0.2500");
    assert_eq!(out["hedge_effectiveness"]["effectiveness"], "98.50");
    let advice = [
        "Hedge ratio deviates from target by 55.00%",
        "Add 110000 notional to reach optimal hedge ratio",
    ];
    assert_eq!(out["recommendations"], json!(advice));
}

#[test]
fn a_futures_hedge_that_is_too_large_is_made_smaller() {
    let out = futures("50000", "0.5");
    assert_eq!(out["hedge_effectiveness"]["current_ratio"], "1.0000");
    assert_eq!(
        out["recommendations"][1],
        "Reduce 25000 notional to reach optimal hedge ratio"
    );
    assert_eq!(futures("50000", "1")["optimal_hedge_ratio"], "0.9500");
    assert!(futures("0", "1")["hedge_effectiveness"]["current_ratio"].is_null());
}

fn commodities(ratio: &str) -> Value {
    let exposure = |name: &str, volume: &str, price: &str, budget: &str, swing: &str| {
        json!({ "commodity": name, "exposure_type": "buy", "volume": volume, "unit": "t", "current_price": price,
                "budget_price": budget, "volatility": swing })
    };
    hedging_analytics::commodities_from_json(&json!({
        "company_id": "c1", "hedge_ratio": ratio, "budget_rate": { "Copper": "8800" },
        "exposures": [
            exposure("Copper", "1000", "8500", "8000", "0.28"),
            exposure("Wheat", "5000", "240", "260", "0.18"),
            exposure("Fuel", "200000", "1.35", "1.20", "0.35"),
        ],
    }))
    .unwrap()
}

#[test]
fn a_commodity_is_over_or_under_one_budget() {
    let out = commodities("0.6");
    let copper = &out["exposure_analysis"][0];
    assert_eq!(copper["exposure_value"], "8500000.00");
    assert_eq!(copper["budget_price"], "8800");
    assert_eq!(copper["budget_value"], "8800000.00");
    // the price is 300 below the budget that counts
    assert_eq!(copper["upside_risk"], "0.00");
    assert_eq!(copper["downside_risk"], "300000.00");
    assert_eq!(out["exposure_analysis"][2]["upside_risk"], "30000.00");
    assert_eq!(out["budget_impact"]["variance"], "-370000.00");
    assert_eq!(out["budget_impact"]["variance_pct"], "-3.58");
    assert_eq!(out["budget_impact"]["status"], "Under Budget");
}

#[test]
fn the_plan_goes_by_how_far_a_price_swings() {
    let out = commodities("0.6");
    let plan = &out["hedge_plan"];
    assert_eq!(plan[0]["hedge_type"], "Futures");
    assert_eq!(plan[0]["hedge_volume"], "600.00");
    assert_eq!(plan[0]["estimated_cost"], "214200.00");
    assert_eq!(plan[1]["hedge_type"], "Options");
    assert_eq!(plan[2]["protection_level"], "0.88");
    assert_eq!(
        out["recommendations"],
        json!(["High volatility commodities need options-based hedging"])
    );
    let advice = commodities("0.3")["recommendations"][0].clone();
    assert_eq!(advice, "Low hedge ratio - consider increasing coverage");
}

fn interest(variable: &str, years: &str, ebitda: Value) -> Value {
    hedging_analytics::interest_from_json(&json!({
        "company_id": "c1", "total_debt": "6000000", "variable_debt": variable, "ebitda": ebitda,
        "rate_shock_scenarios": ["0.0025", "0.02"], "yield_curve_slope": "0.015",
        "exposures": [
            { "debt_id": "D1", "principal": "4000000", "rate_type": "variable", "maturity_years": years },
            { "debt_id": "D2", "principal": "2000000", "rate_type": "fixed", "maturity_years": "4" },
        ],
    }))
    .unwrap()
}

#[test]
fn a_change_of_the_rate_costs_that_much_of_the_variable_debt() {
    let out = interest("4200000", "1.5", json!("2000000"));
    assert_eq!(out["exposure_summary"]["variable_debt_pct"], "70.00");
    assert_eq!(out["exposure_summary"]["fixed_debt"], "1800000.00");
    let [small, large] = [
        &out["sensitivity_analysis"][0],
        &out["sensitivity_analysis"][1],
    ];
    assert_eq!(small["rate_shock_bp"], "25");
    assert_eq!(small["additional_annual_cost"], "10500.00");
    assert_eq!(small["monthly_impact"], "875.00");
    // 84,000 of the 2,000,000 that is earned
    assert_eq!(large["ebitda_impact_pct"], "4.20");
    let without = interest("4200000", "1.5", Value::Null);
    assert!(without["sensitivity_analysis"][0]["ebitda_impact_pct"].is_null());
}

#[test]
fn debt_is_fixed_or_made_longer() {
    let fixed = interest("4200000", "1.5", Value::Null);
    let actions = &fixed["hedge_recommendations"];
    assert_eq!(actions.as_array().unwrap().len(), 1);
    assert_eq!(actions[0]["action"], "FIX");
    assert_eq!(actions[0]["amount"], "1260000.00");
    assert_eq!(actions[0]["target_rate"], "0.0800");
    // exactly 70% is not above it
    assert_eq!(fixed["recommendations"], json!([]));
    let longer = interest("1200000", "0", Value::Null);
    assert_eq!(longer["hedge_recommendations"][0]["action"], "EXTEND");
    assert_eq!(longer["hedge_recommendations"][0]["amount"], "1200000.00");
    assert_eq!(longer["hedge_recommendations"][0]["target_rate"], "0.0650");
    let advice = "Short debt maturity - extend to reduce refinancing risk";
    assert_eq!(longer["recommendations"], json!([advice]));
}

// ------------------------------------------------------- swaps

fn across(years: &str, spot: Value, ois: Value) -> Value {
    json!({
        "company_id": "c1", "fx_spot": spot, "ois_rates": ois,
        "swaps": [{ "swap_id": "CCS1", "notional_1": "1000000", "currency_1": "USD", "rate_1": "0.045",
                    "notional_2": "920000", "currency_2": "EUR", "rate_2": "0.035", "tenor_years": years }],
    })
}

#[test]
fn a_swap_in_two_currencies_is_worth_what_comes_in_less_what_goes_out() {
    let ois = json!({ "USD": "0.04", "EUR": "0.03" });
    let value = |years: &str, spot: Value| {
        let out = derivatives::cross_currency_from_json(&across(years, spot, ois.clone())).unwrap();
        out["swap_valuations"][0].clone()
    };
    let three = value("3", json!({ "USD/EUR": "0.92" }));
    assert_eq!(three["pv_leg_1"], "1011607.62");
    assert_eq!(three["pv_leg_2"], "1012846.13");
    assert_eq!(three["mtm"], "-1238.51");
    assert_eq!(three["cross_currency_basis"], "-100.0000");
    // the same rate the other way round
    let turned = value("3", json!({ "EUR/USD": "1.25" }));
    assert_eq!(turned["pv_leg_2"], "1164773.05");
    // seven years and a half are valued like three, with interest for the half year at the end
    let long = value("7.5", json!({ "USD/EUR": "0.92" }));
    assert_eq!(long["pv_leg_1"], "1026771.69");
    assert_eq!(long["pv_leg_2"], "1030177.10");
}

#[test]
fn what_is_held_in_each_currency_is_signed() {
    let mut asked = across(
        "3",
        json!({ "USD/EUR": "0.92", "GBP/JPY": "190" }),
        json!({}),
    );
    let mut other = asked["swaps"][0].clone();
    other["currency_1"] = json!("GBP");
    other["currency_2"] = json!("JPY");
    asked["swaps"].as_array_mut().unwrap().push(other);
    let out = derivatives::cross_currency_from_json(&asked).unwrap();
    let held = &out["currency_exposure"];
    assert_eq!(held["by_currency"]["USD"], "1000000.00");
    assert_eq!(held["by_currency"]["EUR"], "-920000.00");
    // dollars and pounds cannot be added up
    assert!(held["total_mtm"].is_null());
    assert_eq!(held["mtm_by_currency"].as_object().unwrap().len(), 2);
    let advice = "Complex multi-currency exposure - simplify where possible";
    assert_eq!(out["recommendations"], json!([advice]));
}

#[test]
fn a_pair_without_a_rate_is_refused() {
    let why =
        derivatives::cross_currency_from_json(&across("3", json!({}), json!({}))).unwrap_err();
    assert!(why.contains("CCS1") && why.contains("USD/EUR"));
    let far = across("101", json!({ "USD/EUR": "0.92" }), json!({}));
    assert!(derivatives::cross_currency_from_json(&far)
        .unwrap_err()
        .contains("tenor_years"));
}

fn swap(kind: &str, notional: &str, fixed: &str, floating: &str, frequency: &str) -> Value {
    json!({ "swap_id": "S1", "swap_type": kind, "notional": notional, "fixed_rate": fixed,
            "floating_rate": floating, "tenor_years": 3, "payment_frequency": frequency })
}

fn swaps(swaps: Value) -> Result<Value, String> {
    derivatives::swaps_from_json(&json!({ "company_id": "c1", "ois_rate": "0.03", "swaps": swaps }))
}

#[test]
fn a_swap_is_worth_the_difference_for_the_side_the_company_is_on() {
    let out = swaps(json!([
        swap("receive_fixed", "5000000", "0.05", "0.04", "semi-annual"),
        swap("pay_fixed", "5000000", "0.05", "0.04", "semi-annual"),
        swap("receive_fixed", "1000000", "0.07", "0.05", "monthly"),
    ]))
    .unwrap();
    let line = |number: usize| &out["swap_valuations"][number];
    assert_eq!(line(0)["fixed_leg_pv"], "712417.29");
    assert_eq!(line(0)["floating_leg_pv"], "569933.83");
    assert_eq!(line(0)["market_value"], "142483.46");
    assert_eq!(line(0)["market_value_pct"], "2.8497");
    assert_eq!(line(1)["market_value"], "-142483.46");
    assert_eq!(line(1)["receive_fixed"], false);
    // thirty-six payments, not three
    assert_eq!(line(2)["market_value"], "57345.94");
    let both = &out["counterparty_exposure"];
    assert_eq!(both["net_exposure"], "57345.94");
    assert_eq!(both["gross_exposure"], "342312.86");
    assert_eq!(both["largest_exposure"], "142483.46");
    assert_eq!(out["portfolio_summary"]["pay_fixed_pv"], "-142483.46");
}

#[test]
fn a_swap_with_an_unknown_word_is_refused() {
    let side = swaps(json!([swap("floating", "1", "0.05", "0.04", "annual")])).unwrap_err();
    assert!(side.contains("swap_type"));
    let often = swaps(json!([swap("pay_fixed", "1", "0.05", "0.04", "daily")])).unwrap_err();
    assert!(often.contains("payment_frequency"));
    let none = swaps(json!([])).unwrap();
    assert_eq!(none["counterparty_exposure"]["largest_exposure"], "0.00");
}

// ------------------------------------------------------- liquidity

#[test]
fn cash_is_followed_day_by_day() {
    let day = |date: &str, inflow: &str, outflow: &str| json!({ "date": date, "inflow": inflow, "outflow": outflow });
    let mut asked = json!({
        "company_id": "c1", "starting_cash": "100000", "credit_lines_available": "20000",
        "minimum_cash_requirement": "60000",
        "cash_flows": [
            day("2026-11-05", "5000", "60000"),
            day("2026-11-02", "50000", "20000"),
            day("2026-11-03", "10000", "80000"),
            day("2026-11-04", "30000", "25000"),
        ],
    });
    let out = liquidity::forecast_from_json(&asked).unwrap();
    assert_eq!(out["daily_forecast"][0]["balance"], "130000.00");
    assert_eq!(out["daily_forecast"][1]["balance"], "60000.00");
    let all = &out["forecast_summary"];
    assert_eq!(all["ending_cash"], "10000.00");
    assert_eq!(all["total_outflows"], "185000.00");
    assert_eq!(all["net_change"], "-90000.00");
    assert_eq!(all["min_balance"], "10000.00");
    // exactly the minimum is enough, so only the last day is short
    assert_eq!(out["liquidity_gaps"].as_array().unwrap().len(), 1);
    assert_eq!(out["liquidity_gaps"][0]["shortfall"], "50000.00");
    assert_eq!(out["liquidity_gaps"][0]["credit_shortage"], "30000.00");
    assert_eq!(out["recommendations"].as_array().unwrap().len(), 2);

    asked["cash_flows"][1]["net"] = json!("40000");
    assert!(liquidity::forecast_from_json(&asked)
        .unwrap_err()
        .contains("2026-11-02"));
}

fn coverage(cash: &str, revenue: &str) -> Value {
    liquidity::coverage_from_json(&json!({
        "company_id": "c1", "cash": cash, "marketable_securities": "400000",
        "credit_facilities_available": "300000", "credit_facilities_total": "1000000",
        "current_assets": "1800000", "current_liabilities": "1200000", "monthly_fixed_costs": "350000",
        "monthly_variable_costs": "250000", "monthly_min_revenue": revenue,
    }))
    .unwrap()
}

#[test]
fn how_long_the_money_lasts_with_and_without_the_credit() {
    let out = coverage("250000", "900000");
    assert_eq!(out["position"]["total_liquid_assets"], "950000.00");
    assert_eq!(out["liquidity_ratios"]["current_ratio"], "1.5000");
    assert_eq!(out["liquidity_ratios"]["quick_ratio"], "0.5417");
    assert_eq!(out["liquidity_ratios"]["cash_ratio"], "0.2083");
    assert_eq!(out["liquidity_ratios"]["credit_utilization"], "0.7000");
    assert_eq!(out["coverage_days"], "47.50");
    assert_eq!(out["cash_coverage_days"], "32.50");
    let advice = out["recommendations"].as_array().unwrap();
    assert_eq!(advice.len(), 2);
    assert!(advice[0].as_str().unwrap().starts_with("WARNING"));
    let nothing = json!({ "cash": "1" });
    let nothing = liquidity::coverage_from_json(&nothing).unwrap();
    assert!(nothing["coverage_days"].is_null());
    assert!(nothing["liquidity_ratios"]["quick_ratio"].is_null());
    assert_eq!(nothing["recommendations"], json!([]));
}

#[test]
fn a_loss_of_revenue_is_part_of_the_revenue() {
    let out = coverage("250000", "900000");
    let stress = &out["stress_test"];
    assert_eq!(stress["revenue_drop_30"]["monthly_impact"], "270000.00");
    // 630,000 still comes in, and the costs are 600,000
    assert!(stress["revenue_drop_30"]["runway_days"].is_null());
    // 450,000 comes in, so 950,000 makes up 150,000 a month for 190 days
    assert_eq!(stress["revenue_drop_50"]["runway_days"], "190.00");
    assert_eq!(stress["payment_delay_60"]["monthly_impact"], "540000.00");
}

fn risk(assets: Value, debts: Value, comes: &str) -> Value {
    liquidity::risk_from_json(&json!({
        "company_id": "c1", "reporting_date": "2026-10-31", "liquid_assets": assets, "liabilities": debts,
        "expected_inflows": comes,
    }))
    .unwrap()
}

#[test]
fn a_bank_shows_what_covers_a_bad_month() {
    let asset = |value: &str, haircut: &str, when: &str| json!({ "value": value, "haircut": haircut, "maturity_bucket": when });
    let debt = |value: &str, rate: &str, when: &str| json!({ "value": value, "outflow_rate": rate, "maturity_bucket": when });
    let assets = json!([
        asset("500000", "0.02", "0-30d"),
        asset("300000", "0.15", "1y+"),
        asset("700000", "0", "0-30d")
    ]);
    let debts = json!([
        debt("4000000", "0.1", "0-30d"),
        debt("6000000", "0.05", "90d"),
        debt("2500000", "0.25", "1y+")
    ]);
    let out = risk(assets.clone(), debts.clone(), "325000");
    assert_eq!(out["liquid_asset_buffer"], "1445000.00");
    // 1,325,000 goes out and 325,000 comes in
    assert_eq!(out["lcr_ratio"], "144.50");
    assert_eq!(out["liquidity_risk_rating"], "MEDIUM");
    assert_eq!(out["net_cash_position"], "120000.00");
    assert_eq!(out["survival_horizon_days"], "32");
    assert_eq!(out["nsfr_ratio"], "1583.33");
    let gap = &out["maturity_mismatch"];
    assert_eq!(gap["30_day"], "-2800000.00");
    assert_eq!(gap["90_day"], "-6000000.00");
    assert_eq!(gap["1_year"], "0.00");
    assert_eq!(gap["over_1_year"], "-2200000.00");
    // what comes in counts for three quarters at most: 1,445,000 over 331,250
    let much = risk(assets.clone(), debts.clone(), "9000000");
    assert_eq!(much["lcr_ratio"], "436.23");
    assert_eq!(much["liquidity_risk_rating"], "LOW");
    let little = risk(json!([asset("100000", "0", "30_day")]), debts, "0");
    assert_eq!(little["liquidity_risk_rating"], "HIGH");
    let nothing = risk(assets, json!([]), "0");
    assert!(nothing["lcr_ratio"].is_null() && nothing["survival_horizon_days"].is_null());
    assert_eq!(nothing["liquidity_risk_rating"], "LOW");
}

#[test]
fn a_bank_has_to_say_when_and_what_comes_in() {
    let without = json!({ "liquid_assets": [], "liabilities": [] });
    assert!(liquidity::risk_from_json(&without)
        .unwrap_err()
        .contains("expected_inflows"));
    let odd = json!({ "liquid_assets": [{ "value": "1", "maturity_bucket": "soon" }], "expected_inflows": "0" });
    assert!(liquidity::risk_from_json(&odd)
        .unwrap_err()
        .contains("soon"));
}

// ------------------------------------------------------- cash

fn placing(cash: &str) -> Value {
    let option = |name: &str, least: &str, yields: &str, days: i64| json!({ "name": name, "min_investment": least, "yield_rate": yields, "maturity_days": days });
    cash::optimize_from_json(&json!({
        "company_id": "c1", "current_cash": cash, "target_cash_balance": "500000", "as_of": "2026-11-01",
        "risk_tolerance": "moderate",
        "investment_options": [
            option("T-Bill", "10000", "0.052", 90),
            option("Corporate paper", "100000", "0.061", 30),
            option("Deposit", "0", "0.048", 180),
            option("Repo", "0", "0.030", 7),
            option("Call money", "0", "0.010", 1),
        ],
    }))
    .unwrap()
}

#[test]
fn spare_cash_goes_to_the_best_yield_first_and_only_once() {
    let out = placing("750000");
    assert_eq!(out["excess_cash"], "250000.00");
    let chosen = out["recommended_investments"].as_array().unwrap();
    // 75,000 is below the minimum of the paper; three parts of 30% and the 10% that is left
    let names: Vec<_> = chosen
        .iter()
        .map(|one| one["instrument"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["T-Bill", "Deposit", "Repo", "Call money"]);
    let amounts: Vec<_> = chosen
        .iter()
        .map(|one| one["amount"].as_str().unwrap())
        .collect();
    assert_eq!(amounts, ["75000.00", "75000.00", "75000.00", "25000.00"]);
    assert_eq!(out["not_invested"], "0.00");
    // 0.3 of 5.2%, 4.8% and 3%, and 0.1 of 1%
    assert_eq!(out["expected_yield"], "0.0400");
    assert_eq!(out["maturity_schedule"][0]["date"], "2027-01-30");
    assert_eq!(out["maturity_schedule"][1]["date"], "2027-04-30");
}

#[test]
fn a_large_enough_part_reaches_the_minimum_and_none_leaves_no_yield() {
    let rich = placing("1500000");
    assert_eq!(
        rich["recommended_investments"][0]["instrument"],
        "Corporate paper"
    );
    assert_eq!(rich["recommended_investments"][0]["amount"], "300000.00");
    let long = placing("123456789012345678901234567890.55");
    assert_eq!(long["excess_cash"], "123456789012345678901234067890.55");
    assert_eq!(
        long["recommended_investments"][0]["amount"],
        "37037036703703703670370220367.16"
    );
    let none = placing("400000");
    assert_eq!(none["excess_cash"], "0.00");
    assert_eq!(none["recommended_investments"], json!([]));
    assert!(none["expected_yield"].is_null());
}

#[test]
fn the_books_and_the_bank_are_brought_together() {
    let mut asked = json!({
        "company_id": "c1", "bank_account_id": "BA-1", "statement_date": "2026-10-31",
        "book_balance": "250000", "bank_balance": "246480",
        "outstanding_checks": [{ "reference": "CH-1", "amount": "5000" }, { "reference": "CH-2", "amount": "3500" }],
        "deposits_in_transit": [{ "reference": "D-1", "amount": "12000", "date": "2026-10-30" }],
        "book_adjustments": [{ "description": "Bank charges", "amount": "-20" }],
    });
    let out = cash::reconcile_from_json(&asked).unwrap();
    assert_eq!(out["adjusted_book_balance"], "249980.00");
    assert_eq!(out["adjusted_bank_balance"], "249980.00");
    assert_eq!(out["unexplained_difference"], "0.00");
    assert_eq!(out["reconciliation_status"], "balanced");
    asked["bank_balance"] = json!("246480.01");
    let out = cash::reconcile_from_json(&asked).unwrap();
    assert_eq!(out["unexplained_difference"], "0.01");
    assert_eq!(out["reconciliation_status"], "review_needed");
    asked["bank_balance"] = Value::Null;
    assert!(cash::reconcile_from_json(&asked).is_err());
}

fn covered(assets: &str, debts: &str, daily: Value) -> Value {
    cash::ratios_from_json(&json!({
        "company_id": "c1", "current_assets": assets, "current_liabilities": debts, "inventory": "300000",
        "cash_and_equivalents": "250000", "marketable_securities": "150000", "daily_expenses": daily,
    }))
    .unwrap()
}

#[test]
fn how_well_the_bills_are_covered() {
    let out = covered("1800000", "1200000", json!("50000"));
    assert_eq!(out["current_ratio"], "1.5000");
    assert_eq!(out["quick_ratio"], "1.2500");
    assert_eq!(out["cash_ratio"], "0.3333");
    assert_eq!(out["liquidity_index"], "1.0500");
    assert_eq!(out["defensive_interval"], "8.00");
    // exactly 1.5 is not above it
    assert_eq!(out["assessment"], "weak");
    let long = covered(
        "999999999999999999999999999999.00",
        "333333333333333333333333333333.00",
        Value::Null,
    );
    assert_eq!(long["current_ratio"], "3.0000");
    assert_eq!(long["assessment"], "strong");
    assert!(long["defensive_interval"].is_null());
    let none = covered("500", "0", Value::Null);
    for figure in [
        "current_ratio",
        "quick_ratio",
        "cash_ratio",
        "liquidity_index",
        "assessment",
    ] {
        assert!(none[figure].is_null(), "{figure}");
    }
}

// ------------------------------------------------------- the desk

fn movement(kind: &str, amount: &str, status: &str) -> Value {
    json!({ "transaction_id": "T", "transaction_type": kind, "amount": amount, "status": status })
}

fn desk(movements: Vec<Value>, limits: Value) -> Result<Value, String> {
    operations::from_json(&json!({
        "company_id": "c1", "transactions": movements, "treasury_policy_limits": limits,
        "bank_balances": { "ACC-A": "750000.75", "ACC-B": "400000.50" },
    }))
}

#[test]
fn a_failed_payment_moves_nothing() {
    let movements = vec![
        movement("inflow", "500000.55", "completed"),
        movement("outflow", "250000.25", "pending"),
        movement("outflow", "12000.10", "failed"),
        movement("inflow", "3000.00", "failed"),
        movement("outflow", "1000.00", "completed"),
    ];
    let out = desk(
        movements,
        json!({ "max_single": "200000", "min_cash": "1000000" }),
    )
    .unwrap();
    assert_eq!(out["total_cash"], "1150001.25");
    let all = &out["transactions_summary"];
    assert_eq!(all["total_transactions"], 5);
    assert_eq!(all["total_inflows"], "500000.55");
    assert_eq!(all["total_outflows"], "251000.25");
    assert_eq!(all["net_flow"], "249000.30");
    assert_eq!((&all["pending"], &all["failed"]), (&json!(1), &json!(2)));
    // one of the two payments is above 200,000
    assert_eq!(out["policy_compliance"]["compliance_rate"], "0.5000");
    assert_eq!(out["policy_compliance"]["limits_defined"], 2);
    assert_eq!(out["bank_balance_summary"]["largest_balance"], "750000.75");
    assert_eq!(out["alerts"].as_array().unwrap().len(), 2);
    assert_eq!(
        out["recommendations"],
        json!(["Review failed transactions and resolve issues"])
    );
}

#[test]
fn an_alert_needs_more_than_the_limit() {
    let with_one_failed = |count: usize| {
        let mut all = vec![movement("inflow", "100", "failed")];
        all.resize(count, movement("inflow", "100", "completed"));
        desk(all, json!({})).unwrap()
    };
    assert_eq!(with_one_failed(20)["alerts"], json!([]));
    assert_eq!(
        with_one_failed(19)["alerts"],
        json!(["High failure rate: 1 failed transactions"])
    );
    let waiting = |count: usize| {
        let all = vec![movement("inflow", "1", "pending"); count];
        desk(all, json!({})).unwrap()["alerts"].clone()
    };
    assert_eq!(waiting(20), json!([]));
    assert_eq!(waiting(21), json!(["Many pending transactions: 21"]));
}

#[test]
fn a_movement_with_no_direction_is_refused_and_no_limit_is_no_rate() {
    let odd = desk(vec![movement("Inflow", "1", "completed")], json!({})).unwrap_err();
    assert!(odd.contains("Inflow"));
    let none = desk(vec![], json!({ "max_single": "5" })).unwrap();
    assert!(none["policy_compliance"]["compliance_rate"].is_null());
}

#[test]
fn little_cash_gives_advice() {
    let with = |cash: &str| {
        operations::from_json(&json!({ "bank_balances": { "only": cash } })).unwrap()
            ["recommendations"]
            .clone()
    };
    assert_eq!(with("1000000"), json!([]));
    assert_eq!(
        with("999999.99"),
        json!(["Cash position is low - ensure adequate liquidity"])
    );
    let long =
        json!({ "bank_balances": { "ZWG": "123456789012345678901234567890.55", "USD": "0.45" } });
    let long = operations::from_json(&long).unwrap();
    assert_eq!(long["total_cash"], "123456789012345678901234567891.00");
}

// ------------------------------------------------------- the first figures

fn treasury(changed: &[(&str, &str)]) -> analytics::TreasuryAnalyticsResult {
    let mut asked = json!({
        "company_id": "c1", "total_cash": "2000000", "monthly_inflow": "800000", "monthly_outflow": "500000",
        "short_term_debt": "150000", "total_debt": "900000", "investments": "700000",
        "investment_income": "42000", "fx_exposure": "300000",
    });
    for (key, value) in changed {
        asked[key] = if value.is_empty() {
            Value::Null
        } else {
            json!(value)
        };
    }
    analytics::analyze_treasury(&serde_json::from_value(asked).unwrap())
}

fn kpi(of: &analytics::TreasuryAnalyticsResult, name: &str) -> (String, String) {
    let kpi = of
        .kpis
        .iter()
        .find(|kpi| kpi.name == name)
        .expect("it is there");
    let value = kpi
        .value
        .as_ref()
        .map_or("none".to_string(), |value| value.to_fixed(4));
    (value, kpi.status.clone())
}

fn pair(value: &str, status: &str) -> (String, String) {
    (value.to_string(), status.to_string())
}

#[test]
fn the_first_figures_of_a_treasurer() {
    let out = treasury(&[]);
    assert_eq!(kpi(&out, "Net Cash Flow"), pair("300000.0000", "good"));
    assert_eq!(kpi(&out, "Cash Runway"), pair("120.0000", "good"));
    assert_eq!(kpi(&out, "Debt Service Ratio"), pair("18.7500", "good"));
    // 42,000 on 700,000
    assert_eq!(kpi(&out, "Investment Yield"), pair("6.0000", "good"));
    assert_eq!(kpi(&out, "FX Risk Score"), pair("15.0000", "good"));
    assert_eq!(kpi(&out, "Cash Utilization"), pair("25.9259", "warning"));
    let poor = treasury(&[("total_cash", "400000"), ("short_term_debt", "600000")]);
    assert_eq!(kpi(&poor, "Cash Runway"), pair("24.0000", "critical"));
    assert_eq!(
        kpi(&poor, "Debt Service Ratio"),
        pair("75.0000", "critical")
    );
}

#[test]
fn a_figure_nobody_can_work_out_is_unknown() {
    let out = treasury(&[
        ("monthly_outflow", "0"),
        ("monthly_inflow", "0"),
        ("investment_income", ""),
    ]);
    for name in ["Cash Runway", "Debt Service Ratio", "Investment Yield"] {
        assert_eq!(kpi(&out, name), pair("none", "unknown"), "{name}");
    }
    let empty = analytics::from_json(&json!({})).unwrap();
    assert!(empty["cash_adequacy_days"].is_null() && empty["fx_risk_score"].is_null());
}

#[test]
fn owing_in_another_currency_is_a_risk_as_well() {
    let owed = treasury(&[("fx_exposure", "-400000")]);
    assert_eq!(kpi(&owed, "FX Risk Score"), pair("20.0000", "warning"));
    let far = treasury(&[("fx_exposure", "9000000")]);
    assert_eq!(kpi(&far, "FX Risk Score"), pair("100.0000", "critical"));
}

#[test]
fn very_large_amounts_keep_their_ratios() {
    let out = treasury(&[("total_cash", "1e30"), ("monthly_outflow", "1e28")]);
    assert_eq!(kpi(&out, "Cash Runway"), pair("3000.0000", "good"));
}

#[test]
fn an_option_is_priced_by_the_one_that_was_kept() {
    let out = crate::options::from_json(&json!({
        "company_id": "c1",
        "options": [{ "option_type": "put", "strike_price": "105", "spot_price": "100", "time_to_expiry": "0.25",
                      "volatility": "0.25", "risk_free_rate": "0.05", "notional": "500" }],
    }))
    .unwrap();
    assert_eq!(out["option_valuations"][0]["premium"], "7.1356");
    assert_eq!(out["option_valuations"][0]["delta"], "-0.5901");
    assert_eq!(out["option_valuations"][0]["theta"], "-0.0176");
}
