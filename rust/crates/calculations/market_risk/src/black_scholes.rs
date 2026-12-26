//! The price of an option that can be used on one day only, by Black and Scholes, and how it moves.
//!
//! No dividend. The rate is compounded continuously.

use vimbai_common::numeric::approximation::{
    exponential, natural_logarithm, normal_below, normal_height,
};
use vimbai_common::Money;

use crate::{budget, decimal, one_end};

/// How many places every step keeps.
pub const PLACES: u16 = 34;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terms {
    /// The right to buy, or else to sell.
    pub to_buy: bool,
    pub spot: Money,
    pub strike: Money,
    pub years: Money,
    pub rate: Money,
    pub volatility: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Valued {
    pub premium: Money,
    /// How much the premium moves with the price of the underlying.
    pub delta: Money,
    /// How much delta itself moves.
    pub gamma: Money,
    /// How much the premium changes by waiting a day of a 365-day year.
    pub theta: Money,
    /// How much the premium moves when the volatility goes up by one hundredth.
    pub vega: Money,
}

/// The prices, the time and the volatility have to be above zero.
pub fn value(terms: &Terms) -> Result<Valued, String> {
    let zero = Money::zero();
    for (name, figure) in [
        ("spot_price", &terms.spot),
        ("strike_price", &terms.strike),
        ("time_to_expiry", &terms.years),
        ("volatility", &terms.volatility),
    ] {
        if *figure <= zero {
            return Err(format!("{name}: it has to be above zero"));
        }
    }
    let mut budget = budget();
    let keep = |figure: Money| figure.round(i64::from(PLACES));
    let one = Money::from_i64(1);
    let two = Money::from_i64(2);

    let root = terms.years.square_root().ok_or("time_to_expiry")?;
    let spread = keep(terms.volatility.times(&root));
    if spread.is_zero() {
        return Err("volatility: it is too small to work with".to_string());
    }
    let ratio = decimal(&terms.spot.over(&terms.strike))?;
    let ratio = one_end(natural_logarithm(&ratio, PLACES, &mut budget))?;
    let drift = terms.volatility.pow(2).over(&two).plus(&terms.rate);
    let d1 = keep(ratio.plus(&drift.times(&terms.years)).over(&spread));
    let d2 = d1.minus(&spread);

    let mut below = |x: &Money| one_end(normal_below(&decimal(x)?, PLACES, &mut budget));
    let (below_1, below_2) = (below(&d1)?, below(&d2)?);
    let height = one_end(normal_height(&decimal(&d1)?, PLACES, &mut budget))?;
    let years = terms.rate.times(&terms.years).negate();
    let discount = one_end(exponential(&decimal(&years)?, PLACES, &mut budget))?;
    let strike_today = keep(terms.strike.times(&discount));

    let (delta, strike_part) = if terms.to_buy {
        (below_1, below_2)
    } else {
        (below_1.minus(&one), below_2.minus(&one))
    };
    let strike_part = strike_today.times(&strike_part);
    let decay = terms.spot.times(&height).times(&terms.volatility);
    let decay = decay.over(&two.times(&root)).negate();
    Ok(Valued {
        premium: keep(terms.spot.times(&delta).minus(&strike_part)).max_zero(),
        gamma: keep(height.over(&terms.spot.times(&spread))),
        theta: keep(
            decay
                .minus(&terms.rate.times(&strike_part))
                .over(&Money::from_i64(365)),
        ),
        vega: keep(terms.spot.times(&root).times(&height)).over(&Money::from_i64(100)),
        delta,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("a number")
    }

    fn terms(to_buy: bool, [spot, strike, years, rate, volatility]: [&str; 5]) -> Terms {
        Terms {
            to_buy,
            spot: m(spot),
            strike: m(strike),
            years: m(years),
            rate: m(rate),
            volatility: m(volatility),
        }
    }

    /// The expected figures were worked out by another program, with Python's decimal module.
    #[test]
    fn the_right_to_buy_and_to_sell_match_the_textbook() {
        for (to_buy, numbers, expected) in [
            (
                true,
                ["100", "100", "1", "0.05", "0.2"],
                [
                    "10.45058357218556678165",
                    "0.63683065117561907122",
                    "0.01876201734584689392",
                    "-0.01757267820941971452",
                    "0.37524034691693787837",
                ],
            ),
            (
                false,
                ["100", "90", "0.5", "0.05", "0.25"],
                [
                    "2.21500831901060940789",
                    "-0.20445344829069872262",
                    "0.01604706839987205050",
                    "-0.01063477045905751150",
                    "0.20058835499840063131",
                ],
            ),
        ] {
            let valued = value(&terms(to_buy, numbers)).unwrap();
            let Valued {
                premium,
                delta,
                gamma,
                theta,
                vega,
            } = valued;
            let answer = [premium, delta, gamma, theta, vega].map(|figure| figure.to_fixed(20));
            assert_eq!(answer, expected);
        }
    }

    #[test]
    fn a_very_long_price_keeps_its_digits() {
        let long = ["123456789012345678901.55", "123456789012345678901.55"];
        let numbers = [long[0], long[1], "1", "0.05", "0.2"];
        let bought = value(&terms(true, numbers)).unwrap().premium;
        let sold = value(&terms(false, numbers)).unwrap().premium;
        // buying less selling is the price less the strike today, with e^-0.05 from Python
        let discount = "0.95122942450071400909142531977965";
        let expected = m(long[0]).times(&Money::from_i64(1).minus(&m(discount)));
        assert_eq!(bought.minus(&sold).to_fixed(6), expected.to_fixed(6));
    }

    #[test]
    fn a_figure_that_has_to_be_above_zero_is_refused_by_name() {
        for (place, name) in [
            (0, "spot_price"),
            (1, "strike_price"),
            (2, "time_to_expiry"),
            (4, "volatility"),
        ] {
            let mut numbers = ["100", "100", "1", "0.05", "0.2"];
            numbers[place] = "0";
            assert!(value(&terms(true, numbers)).unwrap_err().contains(name));
        }
    }
}
