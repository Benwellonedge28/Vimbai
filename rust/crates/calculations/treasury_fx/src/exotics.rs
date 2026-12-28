//! Options with something special about them: an average price, the best price, a fixed amount, or a barrier.
//!
//! Each kind has its own textbook price, and all of them stand on Black and Scholes: no dividend, one rate and one
//! volatility for the whole time, and a price that is watched without a pause.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;
use vimbai_market_risk::black_scholes::{self, Terms};
use vimbai_market_risk::growth;

use crate::{above_zero, as_sent, read, text, PLACES};

/// The curve is worked out to twelve more places, because some of its values are multiplied by a figure of up to twelve
/// digits; [`to_the_power`] refuses a larger one.
const CURVE: u16 = 46;

#[derive(Debug, Clone, Deserialize)]
pub struct DerivativeRequest {
    /// `vanilla`, `asian`, `lookback`, `binary` or `barrier`.
    pub option_type: String,
    #[serde(default)]
    pub underlying: String,
    pub spot_price: Money,
    pub strike_price: Money,
    pub volatility: Money,
    pub risk_free_rate: Money,
    /// In years.
    pub time_to_expiry: Money,
    /// The right to buy, or else to sell.
    pub is_call: bool,
    #[serde(default)]
    pub barrier_price: Money,
    /// `knock_in`: the option starts to count when the barrier is touched. `knock_out`: it stops.
    #[serde(default)]
    pub barrier_type: String,
    /// For an average: how many times the price is looked at after today, at equal distances. Today counts as well.
    #[serde(default)]
    pub observations: u32,
}

enum Kind {
    Vanilla,
    Asian { observations: u32 },
    Lookback,
    Binary,
    Barrier { at: Money, below: bool, stops: bool },
}

impl Kind {
    fn of(req: &DerivativeRequest) -> Result<Self, String> {
        Ok(match req.option_type.as_str() {
            "vanilla" => Kind::Vanilla,
            "asian" if req.observations == 0 => {
                return Err("observations is needed and must be above zero".to_string())
            }
            "asian" => Kind::Asian {
                observations: req.observations,
            },
            "lookback" => Kind::Lookback,
            "binary" => Kind::Binary,
            "barrier" => {
                above_zero(&req.barrier_price, "barrier_price")?;
                Kind::Barrier {
                    at: req.barrier_price.clone(),
                    below: req.barrier_price < req.spot_price,
                    stops: match req.barrier_type.as_str() {
                        "knock_out" => true,
                        "knock_in" => false,
                        other => {
                            return Err(format!(
                                "barrier_type {other:?}: use knock_in or knock_out"
                            ))
                        }
                    },
                }
            }
            other => {
                let words = "use vanilla, asian, lookback, binary or barrier";
                return Err(format!("option_type {other:?}: {words}"));
            }
        })
    }

    fn model(&self) -> String {
        match self {
            Kind::Vanilla => "Vanilla Black-Scholes".to_string(),
            Kind::Asian { .. } => "Asian (geometric average) - Kemna-Vorst".to_string(),
            Kind::Lookback => "Lookback (fixed strike) - Conze-Viswanathan".to_string(),
            Kind::Binary => "Binary/Digital cash-or-nothing".to_string(),
            Kind::Barrier { at, stops, .. } => {
                let way = if *stops { "out" } else { "in" };
                format!(
                    "Barrier knock-{way} at {} - Reiner-Rubinstein",
                    at.to_every_place()
                )
            }
        }
    }

    fn price(&self, terms: &Terms) -> Result<Money, String> {
        match self {
            Kind::Vanilla => Ok(black_scholes::value(terms)?.premium),
            Kind::Asian { observations } => average(terms, *observations),
            Kind::Lookback => best(terms),
            Kind::Binary => fixed_amount(terms),
            Kind::Barrier { at, below, stops } => barrier(terms, at, *below, *stops),
        }
    }
}

fn whole(number: i64) -> Money {
    Money::from_i64(number)
}

fn keep(figure: Money) -> Money {
    figure.round(i64::from(PLACES))
}

/// Turned round for the right to sell.
fn turned(figure: &Money, turn: bool) -> Money {
    if turn {
        figure.negate()
    } else {
        figure.clone()
    }
}

/// The figures every formula below uses.
struct Common {
    root: Money,
    /// The volatility over the whole time.
    spread: Money,
    /// The volatility times itself.
    square: Money,
    /// What 1 at the end is worth today.
    today: Money,
}

impl Common {
    fn of(terms: &Terms) -> Result<Self, String> {
        for (name, figure) in [
            ("spot_price", &terms.spot),
            ("strike_price", &terms.strike),
            ("time_to_expiry", &terms.years),
            ("volatility", &terms.volatility),
        ] {
            above_zero(figure, name)?;
        }
        let root = terms.years.square_root().ok_or("time_to_expiry")?;
        let spread = keep(terms.volatility.times(&root));
        above_zero(&spread, "volatility")?;
        Ok(Self {
            root,
            spread,
            square: terms.volatility.pow(2),
            today: growth::e_to(&terms.rate.times(&terms.years).negate(), PLACES)?,
        })
    }

    /// How far a price is above another one, in swings, with the growth of the time added.
    fn above(&self, terms: &Terms, price: &Money, other: &Money) -> Result<Money, String> {
        let apart = growth::logarithm(&price.over(other), PLACES)?;
        let drift = terms.rate.plus(&self.square.over(&whole(2)));
        Ok(keep(
            apart.plus(&drift.times(&terms.years)).over(&self.spread),
        ))
    }
}

/// The amount `price` to a power that can be large. More than a million millions is refused: the digits would run out.
fn to_the_power(price: &Money, power: &Money) -> Result<Money, String> {
    let logarithm = growth::logarithm(price, PLACES)?.times(power);
    if logarithm > whole(27) {
        return Err("volatility: it is too small for this rate and these prices".to_string());
    }
    growth::e_to(&logarithm, CURVE)
}

/// The average is the geometric one, for which there is an exact price. The usual average is never lower, so the right to
/// buy at it is worth at least this much, and the right to sell at most.
fn average(terms: &Terms, observations: u32) -> Result<Money, String> {
    let two = whole(2);
    let times = whole(i64::from(observations));
    let square = terms.volatility.pow(2);
    let part = times.times(&two).plus(&whole(1));
    let part = part.over(&times.plus(&whole(1)).times(&whole(6)));
    let calmer = keep(square.times(&part));
    // the average grows at half the pace, and swings less
    let growing = terms
        .rate
        .minus(&square.over(&two))
        .plus(&calmer)
        .over(&two);
    let shifted = growth::e_to(&growing.minus(&terms.rate).times(&terms.years), PLACES)?;
    let volatility = calmer.square_root().ok_or("volatility")?;
    let same = Terms {
        spot: keep(terms.spot.times(&shifted)),
        volatility,
        ..terms.clone()
    };
    Ok(black_scholes::value(&same)?.premium)
}

/// Used at the best price there was from today to the end.
fn best(terms: &Terms) -> Result<Money, String> {
    // the formula divides by the rate; right beside zero it can be used on both sides
    let near = Money::from_i64(1).over(&whole(10_000_000_000));
    if terms.rate.abs() < near {
        let beside = |rate: Money| {
            best(&Terms {
                rate,
                ..terms.clone()
            })
        };
        let both = beside(near.clone())?.plus(&beside(near.negate())?);
        return Ok(both.over(&whole(2)));
    }
    let common = Common::of(terms)?;
    let sell = !terms.to_buy;
    let ahead = turned(&terms.spot.minus(&terms.strike), sell).max_zero();
    let from = if ahead.is_zero() {
        &terms.strike
    } else {
        &terms.spot
    };
    let below = |x: Money| growth::below(&turned(&x, sell), CURVE);

    let d = common.above(terms, &terms.spot, from)?;
    let twice = terms.rate.times(&whole(2));
    let back = keep(twice.times(&common.root).over(&terms.volatility));
    let below_d = below(d.clone())?;
    let usual = terms.spot.times(&below_d).minus(
        &from
            .times(&common.today)
            .times(&below(d.minus(&common.spread))?),
    );
    let power = twice.over(&common.square).negate();
    let grown = below_d.over(&common.today);
    let again = to_the_power(&terms.spot.over(from), &power)?.times(&below(d.minus(&back))?);
    let more = terms
        .spot
        .times(&common.today)
        .times(&common.square)
        .over(&twice)
        .times(&grown.minus(&again));
    let price = usual.plus(&more);
    Ok(keep(ahead.times(&common.today).plus(&turned(&price, sell))).max_zero())
}

/// The strike is paid when the option can be used at the end, and nothing when it cannot.
fn fixed_amount(terms: &Terms) -> Result<Money, String> {
    let common = Common::of(terms)?;
    let d = common.above(terms, &terms.spot, &terms.strike)?;
    let chance = growth::below(&turned(&d.minus(&common.spread), !terms.to_buy), CURVE)?;
    Ok(keep(terms.strike.times(&common.today).times(&chance)))
}

/// The usual option that starts, or stops, to count when the price touches the barrier.
fn barrier(terms: &Terms, at: &Money, down: bool, stops: bool) -> Result<Money, String> {
    let usual = black_scholes::value(terms)?.premium;
    let common = Common::of(terms)?;
    let sell = !terms.to_buy;
    let (spot, strike) = (&terms.spot, &terms.strike);
    let paid = strike.times(&common.today);
    let power = terms
        .rate
        .times(&whole(2))
        .over(&common.square)
        .minus(&whole(1));
    let far = at.over(spot);
    let on_strike = to_the_power(&far, &power)?;
    let on_spot = on_strike.times(&far.pow(2));

    // one part of the price: the spot and the strike, each times a part of the curve
    let part = |x: Money, turn: bool, by: Option<(&Money, &Money)>| -> Result<Money, String> {
        let first = growth::below(&turned(&x, turn), CURVE)?;
        let second = growth::below(&turned(&x.minus(&common.spread), turn), CURVE)?;
        let (mut first, mut second) = (spot.times(&first), paid.times(&second));
        if let Some((by_first, by_second)) = by {
            (first, second) = (first.times(by_first), second.times(by_second));
        }
        Ok(turned(&first.minus(&second), sell))
    };
    let turned_back = Some((&on_spot, &on_strike));
    let mirrored = at.times(at).over(spot);
    let a = || part(common.above(terms, spot, strike)?, sell, None);
    let b = || part(common.above(terms, spot, at)?, sell, None);
    let c = || part(common.above(terms, &mirrored, strike)?, !down, turned_back);
    let d = || part(common.above(terms, at, spot)?, !down, turned_back);

    let starts = match (terms.to_buy, down, strike >= at) {
        (true, true, true) | (false, false, false) => c()?,
        (true, false, true) | (false, true, false) => a()?,
        (true, true, false) | (false, false, true) => a()?.minus(&b()?).plus(&d()?),
        (true, false, false) | (false, true, true) => b()?.minus(&c()?).plus(&d()?),
    };
    let starts = keep(starts).max_zero();
    Ok(if stops {
        usual.minus(&starts).max_zero()
    } else {
        starts
    })
}

/// The price, and how much it moves with each figure behind it.
///
/// - `delta` and `gamma`: with the price of the underlying, and how much delta itself moves;
/// - `vega` and `rho`: when the volatility, or the rate, goes up by one hundredth;
/// - `theta`: by waiting a day of a 365-day year.
///
/// Each is worked out from the price of the option itself, a millionth of the figure up and down.
///
/// Until 2026-12-26 an average was counted as calmer twice, the best price was the usual one times 1.5, a barrier took a
/// part of the usual price that did not look at the way the price takes, the movements were always those of the usual
/// option, and a kind that was not known was priced as a usual one.
pub fn price_derivative(req: &DerivativeRequest) -> Result<Value, String> {
    let kind = Kind::of(req)?;
    let terms = Terms {
        to_buy: req.is_call,
        spot: req.spot_price.clone(),
        strike: req.strike_price.clone(),
        years: req.time_to_expiry.clone(),
        rate: req.risk_free_rate.clone(),
        volatility: req.volatility.clone(),
    };
    let price = kind.price(&terms)?;
    let millionth = Money::from_i64(1).over(&whole(1_000_000));
    let around = |set: &dyn Fn(&mut Terms, &Money), step: &Money| -> Result<[Money; 2], String> {
        let at = |step: &Money| {
            let mut moved = terms.clone();
            set(&mut moved, step);
            kind.price(&moved)
        };
        Ok([at(step)?, at(&step.negate())?])
    };
    let slope = |[up, down]: &[Money; 2], step: &Money| up.minus(down).over(&step.times(&whole(2)));

    let step = terms.spot.times(&millionth);
    let spots = around(&|terms, by| terms.spot = terms.spot.plus(by), &step)?;
    let bend = spots[0].plus(&spots[1]).minus(&price.times(&whole(2)));
    let (delta, gamma) = (slope(&spots, &step), bend.over(&step.pow(2)));
    let step = terms.volatility.times(&millionth);
    let vega = around(
        &|terms, by| terms.volatility = terms.volatility.plus(by),
        &step,
    )?;
    let vega = slope(&vega, &step).over(&whole(100));
    let rho = around(&|terms, by| terms.rate = terms.rate.plus(by), &millionth)?;
    let rho = slope(&rho, &millionth).over(&whole(100));
    let step = terms.years.times(&millionth);
    let theta = around(&|terms, by| terms.years = terms.years.plus(by), &step)?;
    let theta = slope(&theta, &step).negate().over(&whole(365));

    Ok(json!({
        "option_type": req.option_type,
        "underlying": req.underlying,
        "estimated_price": text(&price, 4),
        "delta": text(&delta, 4),
        "gamma": text(&gamma, 6),
        "vega": text(&vega, 4),
        "theta": text(&theta, 4),
        "rho": text(&rho, 4),
        "model_used": kind.model(),
        "parameters": {
            "spot_price": as_sent(&terms.spot),
            "strike_price": as_sent(&terms.strike),
            "time_to_expiry": terms.years,
            "volatility": terms.volatility,
            "risk_free_rate": terms.rate,
            "is_call": terms.to_buy,
        },
    }))
}

pub fn from_json(payload: &Value) -> Result<Value, String> {
    price_derivative(&read(payload)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(option_type: &str, strike: &str, is_call: bool) -> DerivativeRequest {
        serde_json::from_value(json!({
            "option_type": option_type, "underlying": "ZWG/USD", "is_call": is_call,
            "spot_price": "100", "strike_price": strike, "volatility": "0.25",
            "risk_free_rate": "0.06", "time_to_expiry": "1", "observations": 12,
        }))
        .expect("a request")
    }

    fn terms(req: &DerivativeRequest) -> Terms {
        Terms {
            to_buy: req.is_call,
            spot: req.spot_price.clone(),
            strike: req.strike_price.clone(),
            years: req.time_to_expiry.clone(),
            rate: req.risk_free_rate.clone(),
            volatility: req.volatility.clone(),
        }
    }

    fn price(req: &DerivativeRequest) -> String {
        Kind::of(req)
            .unwrap()
            .price(&terms(req))
            .unwrap()
            .to_fixed(8)
    }

    /// Checked in Python by adding up the chance of every highest and lowest price, without the formula.
    #[test]
    fn the_best_price_matches_a_sum_over_all_prices() {
        for (strike, is_call, expected) in [
            ("85", true, "38.15243076"),
            ("105", true, "19.63956393"),
            ("85", false, "4.83982548"),
            ("105", false, "19.87814157"),
        ] {
            assert_eq!(price(&asked("lookback", strike, is_call)), expected);
        }
    }

    /// Checked in Python by adding up every end that is reached without touching the barrier, without the formula.
    #[test]
    fn a_barrier_matches_a_sum_over_all_ends() {
        for (strike, is_call, at, starts, stops) in [
            ("85", true, "80", "1.46981940", "20.75686921"),
            ("85", true, "95", "13.80663745", "8.42005116"),
            ("85", true, "107", "21.72850356", "0.49818504"),
            ("85", true, "130", "15.15579611", "7.07089250"),
            ("120", true, "80", "0.06788033", "5.25618826"),
            ("120", true, "95", "2.40886561", "2.91520298"),
            ("120", true, "107", "5.32406858", "0.00000000"),
            ("120", true, "130", "5.24108783", "0.08298075"),
            ("85", false, "80", "2.25643882", "0.02023514"),
            ("85", false, "95", "2.27667396", "0.00000000"),
            ("85", false, "107", "0.86649141", "1.41018255"),
            ("85", false, "130", "0.01460707", "2.26206689"),
            ("120", false, "80", "11.88695364", "6.44885898"),
            ("120", false, "95", "17.81203431", "0.52377830"),
            ("120", false, "107", "11.17806065", "7.15775197"),
            ("120", false, "130", "0.99349376", "17.34231885"),
        ] {
            let mut req = asked("barrier", strike, is_call);
            req.barrier_price = Money::parse(at).unwrap();
            req.barrier_type = "knock_in".to_string();
            assert_eq!(price(&req), starts, "{strike} {is_call} {at} in");
            req.barrier_type = "knock_out".to_string();
            assert_eq!(price(&req), stops, "{strike} {is_call} {at} out");
        }
    }

    /// Checked in Python from the law of the average itself.
    #[test]
    fn an_average_and_a_fixed_amount_match_the_textbook() {
        assert_eq!(price(&asked("asian", "105", true)), "4.40137448");
        assert_eq!(price(&asked("asian", "105", false)), "6.78489387");
        assert_eq!(price(&asked("binary", "105", true)), "46.28372220");
        assert_eq!(price(&asked("binary", "105", false)), "52.60155382");
    }

    #[test]
    fn the_movements_are_those_of_the_option_itself() {
        let vanilla = price_derivative(&asked("vanilla", "105", true)).unwrap();
        let valued = black_scholes::value(&terms(&asked("vanilla", "105", true))).unwrap();
        assert_eq!(vanilla["delta"], valued.delta.to_fixed(4));
        assert_eq!(vanilla["gamma"], valued.gamma.to_fixed(6));
        assert_eq!(vanilla["vega"], valued.vega.to_fixed(4));
        assert_eq!(vanilla["theta"], valued.theta.to_fixed(4));
        let best = price_derivative(&asked("lookback", "105", true)).unwrap();
        assert_ne!(best["delta"], vanilla["delta"]);
        assert_eq!(best["delta"], "1.0504");
        assert_eq!(best["rho"], "0.4569");
    }

    #[test]
    fn the_best_price_can_be_worked_out_without_a_rate() {
        let mut req = asked("lookback", "105", true);
        req.risk_free_rate = Money::zero();
        assert_eq!(price(&req), "17.00993200");
    }

    #[test]
    fn a_barrier_that_is_touched_already_leaves_the_usual_option() {
        let mut req = asked("barrier", "105", true);
        req.barrier_price = req.spot_price.clone();
        req.barrier_type = "knock_in".to_string();
        assert_eq!(price(&req), price(&asked("vanilla", "105", true)));
        req.barrier_type = "knock_out".to_string();
        assert_eq!(price(&req), "0.00000000");
    }

    #[test]
    fn what_cannot_be_priced_is_refused_by_name() {
        let refused = |req: DerivativeRequest| price_derivative(&req).unwrap_err();
        assert!(refused(asked("rainbow", "105", true)).contains("rainbow"));
        assert!(refused(asked("barrier", "105", true)).contains("barrier_price"));
        let mut req = asked("asian", "105", true);
        req.observations = 0;
        assert!(refused(req).contains("observations"));
        for kind in ["vanilla", "asian", "lookback", "binary"] {
            let mut req = asked(kind, "105", true);
            req.time_to_expiry = Money::zero();
            assert!(refused(req).contains("time_to_expiry"), "{kind}");
        }
        let mut req = asked("barrier", "105", true);
        req.barrier_type = "knock_out".to_string();
        req.barrier_price = Money::from_i64(120);
        req.volatility = Money::parse("0.01").unwrap();
        assert!(refused(req).contains("volatility"));
    }
}
