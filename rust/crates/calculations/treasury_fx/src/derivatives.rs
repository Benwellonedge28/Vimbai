//! What swaps are worth: one of interest in two currencies, and one of a fixed against a floating rate.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{above_zero, discount, hundredths, percent, read, text, text_or_null};

/// A swap over more years than this is refused, so that one request cannot use up the machine.
const MOST_YEARS: i64 = 100;

#[derive(Debug, Clone, Deserialize)]
pub struct CrossCurrencySwap {
    pub swap_id: String,
    /// The company receives this amount and its interest.
    pub notional_1: Money,
    pub currency_1: String,
    /// The interest of a year that was agreed, as a part of 1.
    pub rate_1: Money,
    /// And pays this amount and its interest.
    pub notional_2: Money,
    pub currency_2: String,
    pub rate_2: Money,
    pub tenor_years: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CrossCurrencySwapRequest {
    #[serde(default)]
    pub company_id: String,
    pub swaps: Vec<CrossCurrencySwap>,
    /// `USD/EUR` is how many euros one dollar is worth.
    #[serde(default)]
    pub fx_spot: BTreeMap<String, Money>,
    /// The rate to count back with for each currency, compounded without a pause. The rate that was agreed when there is
    /// none.
    #[serde(default)]
    pub ois_rates: BTreeMap<String, Money>,
}

impl CrossCurrencySwapRequest {
    /// An amount of the second currency of a swap in its first.
    fn in_the_first(&self, amount: &Money, swap: &CrossCurrencySwap) -> Result<Money, String> {
        let (first, second) = (&swap.currency_1, &swap.currency_2);
        if first == second {
            return Ok(amount.clone());
        }
        let pair = format!("{first}/{second}");
        let turned = format!("{second}/{first}");
        if let Some(rate) = self.fx_spot.get(&pair) {
            above_zero(rate, &pair)?;
            return Ok(amount.over(rate));
        }
        let rate = self
            .fx_spot
            .get(&turned)
            .ok_or_else(|| format!("fx_spot: there is no rate for {pair}"))?;
        above_zero(rate, &turned)?;
        Ok(amount.times(rate))
    }
}

/// What an amount with yearly interest is worth today. The interest is paid after every full year, and for the part of a
/// year that is left at the end, together with the amount.
fn worth_today(
    amount: &Money,
    agreed: &Money,
    rate: &Money,
    years: &Money,
) -> Result<Money, String> {
    let whole = years.truncate();
    let mut paid = discount(rate, years)?;
    let mut year = Money::from_i64(1);
    while year <= whole {
        paid = paid.plus(&agreed.times(&discount(rate, &year)?));
        year = year.plus(&Money::from_i64(1));
    }
    let left = years.minus(&whole);
    paid = paid.plus(&agreed.times(&left).times(&discount(rate, years)?));
    Ok(amount.times(&paid))
}

/// A cross-currency swap is what comes in less what goes out, both today and in the first currency of the swap.
///
/// - `cross_currency_basis` is the second agreed rate less the first, in hundredths of a percent;
/// - `by_currency` is what is received less what has to be paid at the end, in each currency;
/// - swaps that are worth amounts in different currencies cannot be added up: then `total_mtm` is null, and
///   `mtm_by_currency` has them all.
///
/// Until 2026-12-26 the second currency was multiplied by the rate instead of divided by it, a pair without a rate was
/// counted at 1, interest for a part of a year was forgotten, and over five years it was worked out in another way than
/// below.
pub fn value_cross_currency_swaps(req: &CrossCurrencySwapRequest) -> Result<Value, String> {
    let mut lines = Vec::new();
    let mut worth: BTreeMap<&str, Money> = BTreeMap::new();
    let mut held: BTreeMap<&str, Money> = BTreeMap::new();
    for swap in &req.swaps {
        let of_swap = |why: String| format!("{}: {why}", swap.swap_id);
        above_zero(&swap.tenor_years, "tenor_years").map_err(of_swap)?;
        if swap.tenor_years > Money::from_i64(MOST_YEARS) {
            return Err(of_swap(format!("tenor_years is more than {MOST_YEARS}")));
        }
        let back_1 = req.ois_rates.get(&swap.currency_1).unwrap_or(&swap.rate_1);
        let back_2 = req.ois_rates.get(&swap.currency_2).unwrap_or(&swap.rate_2);
        let years = &swap.tenor_years;
        let comes_in =
            worth_today(&swap.notional_1, &swap.rate_1, back_1, years).map_err(of_swap)?;
        let goes_out =
            worth_today(&swap.notional_2, &swap.rate_2, back_2, years).map_err(of_swap)?;
        let goes_out = req.in_the_first(&goes_out, swap).map_err(of_swap)?;
        let value = comes_in.minus(&goes_out);
        let basis = swap
            .rate_2
            .minus(&swap.rate_1)
            .times(&Money::from_i64(10_000));
        lines.push(json!({
            "swap_id": swap.swap_id,
            "notional_1": text(&swap.notional_1, 2),
            "currency_1": swap.currency_1,
            "notional_2": text(&swap.notional_2, 2),
            "currency_2": swap.currency_2,
            "rate_1": swap.rate_1,
            "rate_2": swap.rate_2,
            "tenor_years": swap.tenor_years,
            "pv_leg_1": text(&comes_in, 2),
            "pv_leg_2": text(&goes_out, 2),
            "mtm": text(&value, 2),
            "mtm_currency1": text(&value, 2),
            "cross_currency_basis": text(&basis, 4),
        }));
        added(&mut worth, &swap.currency_1, &value);
        added(&mut held, &swap.currency_1, &swap.notional_1);
        added(&mut held, &swap.currency_2, &swap.notional_2.negate());
    }
    let total = match worth.len() {
        0 => Some(Money::zero()),
        1 => worth.values().next().cloned(),
        _ => None,
    };
    let mut recommendations = Vec::new();
    if worth
        .values()
        .any(|value| value.abs() > Money::from_i64(1_000_000))
    {
        recommendations.push("Significant MTM - review counterparty exposure");
    }
    if held.len() > 3 {
        recommendations.push("Complex multi-currency exposure - simplify where possible");
    }
    Ok(json!({
        "company_id": req.company_id,
        "swap_valuations": lines,
        "currency_exposure": {
            "total_mtm": text_or_null(total.as_ref(), 2),
            "mtm_by_currency": in_text(&worth),
            "by_currency": in_text(&held),
        },
        "recommendations": recommendations,
    }))
}

fn added<'a>(to: &mut BTreeMap<&'a str, Money>, key: &'a str, amount: &Money) {
    let sum = to.entry(key).or_insert_with(Money::zero);
    *sum = sum.plus(amount);
}

fn in_text(amounts: &BTreeMap<&str, Money>) -> BTreeMap<String, Value> {
    let one = |(key, amount): (&&str, &Money)| (key.to_string(), text(amount, 2));
    amounts.iter().map(one).collect()
}

pub fn cross_currency_from_json(payload: &Value) -> Result<Value, String> {
    value_cross_currency_swaps(&read(payload)?)
}

#[derive(Debug, Clone, Deserialize)]
pub struct Swap {
    pub swap_id: String,
    /// `pay_fixed` or `receive_fixed`.
    pub swap_type: String,
    pub notional: Money,
    pub fixed_rate: Money,
    pub floating_rate: Money,
    pub tenor_years: u32,
    /// `annual`, `semi-annual`, `quarterly` or `monthly`.
    pub payment_frequency: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SwapValuationRequest {
    #[serde(default)]
    pub company_id: String,
    #[serde(default)]
    pub swaps: Vec<Swap>,
    /// The yearly rate to count back with.
    pub ois_rate: Money,
}

/// A swap is worth the difference between the two rates on every day of payment, each counted back to today.
///
/// - the floating rate of today is taken for all the payments, and one rate counts them all back: a `current_yield_curve`
///   that is sent is not used;
/// - the net exposure is what all the swaps together are worth, and never below zero; the gross one adds them up without
///   their signs.
///
/// Until 2026-12-26 a swap that pays the fixed rate was valued as if it received it, monthly payments were counted as
/// yearly ones, and the net exposure was the gross one.
pub fn value_swaps(req: &SwapValuationRequest) -> Result<Value, String> {
    let one = Money::from_i64(1);
    let growth = one.plus(&req.ois_rate);
    above_zero(&growth, "1 + ois_rate")?;
    let growth = vimbai_market_risk::growth::logarithm(&growth, crate::PLACES)?;

    let mut lines = Vec::new();
    let (mut receives, mut pays, mut gross) = (Money::zero(), Money::zero(), Money::zero());
    let mut largest = Money::zero();
    for swap in &req.swaps {
        let refused = |why: String| format!("{}: {why}", swap.swap_id);
        let in_a_year: u32 = match swap.payment_frequency.as_str() {
            "annual" => 1,
            "semi-annual" => 2,
            "quarterly" => 4,
            "monthly" => 12,
            other => {
                let words = "use annual, semi-annual, quarterly or monthly";
                return Err(refused(format!("payment_frequency {other:?}: {words}")));
            }
        };
        let receive_fixed = match swap.swap_type.as_str() {
            "receive_fixed" => true,
            "pay_fixed" => false,
            other => {
                return Err(refused(format!(
                    "swap_type {other:?}: use pay_fixed or receive_fixed"
                )))
            }
        };
        if i64::from(swap.tenor_years) > MOST_YEARS {
            return Err(refused(format!("tenor_years is more than {MOST_YEARS}")));
        }
        let parts = Money::from_u64(u64::from(in_a_year));
        let step = discount(&growth, &one.over(&parts))?;
        let (mut today, mut all) = (one.clone(), Money::zero());
        for _ in 0..swap.tenor_years * in_a_year {
            today = today.times(&step).round(i64::from(crate::PLACES));
            all = all.plus(&today);
        }
        let leg = |rate: &Money| swap.notional.times(rate).times(&all).over(&parts);
        let (fixed, floating) = (leg(&swap.fixed_rate), leg(&swap.floating_rate));
        let value = if receive_fixed {
            fixed.minus(&floating)
        } else {
            floating.minus(&fixed)
        };
        lines.push(json!({
            "swap_id": swap.swap_id,
            "type": swap.swap_type,
            "notional": text(&swap.notional, 2),
            "fixed_rate": swap.fixed_rate,
            "floating_rate": swap.floating_rate,
            "fixed_leg_pv": text(&fixed, 2),
            "floating_leg_pv": text(&floating, 2),
            "market_value": text(&value, 2),
            "market_value_pct": text_or_null(percent(&value, &swap.notional).as_ref(), 4),
            "receive_fixed": receive_fixed,
        }));
        let side = if receive_fixed {
            &mut receives
        } else {
            &mut pays
        };
        *side = side.plus(&value);
        gross = gross.plus(&value.abs());
        if value > largest {
            largest = value;
        }
    }
    let total = receives.plus(&pays);
    let notional = Money::sum(req.swaps.iter().map(|swap| &swap.notional));
    let mut recommendations = Vec::new();
    if total < notional.times(&hundredths(-10)) {
        recommendations.push("Significant negative MTM - monitor counterparty risk");
    }
    if largest > notional.times(&hundredths(30)) {
        recommendations
            .push("Concentrated exposure to single counterparty - consider diversification");
    }
    Ok(json!({
        "company_id": req.company_id,
        "swap_valuations": lines,
        "portfolio_summary": {
            "total_mtm": text(&total, 2),
            "receive_fixed_pv": text(&receives, 2),
            "pay_fixed_pv": text(&pays, 2),
            "swap_count": req.swaps.len(),
        },
        "counterparty_exposure": {
            "net_exposure": text(&total.max_zero(), 2),
            "gross_exposure": text(&gross, 2),
            "largest_exposure": text(&largest, 2),
        },
        "recommendations": recommendations,
    }))
}

pub fn swaps_from_json(payload: &Value) -> Result<Value, String> {
    value_swaps(&read(payload)?)
}
