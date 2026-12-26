//! Exact, unbounded monetary amounts.
//!
//! Every other module in the workspace works in `f64`, which is fine for
//! parity with the Python services that produced them but caps out around
//! 15 significant digits: past that, cents vanish, and sums of ordinary
//! large balances drift. `Money` is the type to use wherever an amount can
//! be arbitrarily large: it is a decimal with unbounded precision and
//! scale, so a billion-trillion-unit balance, a hyperinflated currency or a
//! ledger of millions of entries all stay exact.
//!
//! The type serialises as a JSON *string* so that no amount is ever
//! round-tripped through a binary float.
use std::cmp::Ordering;
use std::fmt;
use std::iter::Sum;
use std::num::NonZeroUsize;
use std::ops::{Add, Div, Mul, Neg, Sub};
use std::str::FromStr;

use bigdecimal::num_bigint::{BigInt, BigUint};
use bigdecimal::{BigDecimal, RoundingMode, ToPrimitive};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Anything that can go wrong converting into or out of a [`Money`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyError(pub String);

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for MoneyError {}

/// The reason a bounded, plain decimal literal could not be admitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlainDecimalError {
    Invalid,
    DigitBudget,
}

/// Check a plain decimal before allocating an arbitrary-precision number.
/// Return the number of fractional places needed to represent its value exactly.
pub fn measure_plain_decimal(
    text: &str,
    digit_budget: NonZeroUsize,
) -> Result<usize, PlainDecimalError> {
    let unsigned = text
        .strip_prefix('-')
        .or_else(|| text.strip_prefix('+'))
        .unwrap_or(text);
    let mut digits = 0;
    let mut fractional_digits = 0;
    let mut exact_scale = 0;
    let mut after_point = false;
    for byte in unsigned.bytes() {
        match byte {
            b'0'..=b'9' => {
                if digits == digit_budget.get() {
                    return Err(PlainDecimalError::DigitBudget);
                }
                digits += 1;
                if after_point {
                    fractional_digits += 1;
                    if byte != b'0' {
                        exact_scale = fractional_digits;
                    }
                }
            }
            b'.' if !after_point => after_point = true,
            _ => return Err(PlainDecimalError::Invalid),
        }
    }
    if digits == 0 {
        return Err(PlainDecimalError::Invalid);
    }
    Ok(exact_scale)
}

/// An exact decimal amount with unbounded magnitude and precision.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Money(BigDecimal);

impl Money {
    /// An exact zero.
    pub fn zero() -> Self {
        Money(zero_dec())
    }

    /// The most zeros an exponent may add to the digits that were written.
    const EXPONENT_REACH: u64 = 100_000;

    /// Build from a decimal literal. No precision is lost, so `"1e400"` and a
    /// 400-digit integer are both fine.
    ///
    /// Digits that are written out have no limit here: the text itself pays
    /// for them. An exponent is different. `1e-8000000` is ten characters, but
    /// adding one to it takes seconds and a few more digits would never
    /// finish, so an exponent reaching past [`Self::EXPONENT_REACH`] places
    /// is refused.
    pub fn parse(text: &str) -> Result<Self, MoneyError> {
        let text = text.trim();
        let amount = BigDecimal::from_str(text)
            .map_err(|e| MoneyError(format!("not a valid amount: {text} ({e})")))?;
        let places = amount.fractional_digit_count().unsigned_abs();
        if places > Self::EXPONENT_REACH.saturating_add(text.len() as u64) {
            return Err(MoneyError(
                "not a valid amount: the exponent is too large".to_string(),
            ));
        }
        Ok(Money(amount))
    }

    /// Lossless conversion from an integer amount.
    pub fn from_i64(value: i64) -> Self {
        Money(BigDecimal::from(value))
    }

    /// Lossless conversion from a `u64`.
    pub fn from_u64(value: u64) -> Self {
        Money(BigDecimal::from(value))
    }

    /// Convert a float through its shortest round-trip decimal form. The
    /// float is *not* the source of truth for money, but this keeps a
    /// `0.1` coming in from an API as exactly `0.1` rather than
    /// `0.1000000000000000055511151231257827`.
    pub fn from_f64_shortest(value: f64) -> Result<Self, MoneyError> {
        if !value.is_finite() {
            return Err(MoneyError(format!("amount must be finite, got {value}")));
        }
        Money::parse(&format!("{value}"))
    }

    /// The number written in a JSON body, digit for digit as far as JSON
    /// kept it. Whole numbers longer than fifteen digits stay as they are; a
    /// float in between would change their last digits.
    pub fn from_number(number: &serde_json::Number) -> Result<Self, MoneyError> {
        let text = number.to_string();
        // JSON writes the whole float 1000000 as `1000000.0`; the `.0` is not a
        // place anybody gave
        Money::parse(text.strip_suffix(".0").unwrap_or(&text))
    }

    /// Read a money figure as it arrives on the wire, exactly.
    ///
    /// A decimal string keeps every digit it carries, which is the only way a
    /// figure beyond a double's reach survives the trip. A JSON number is taken
    /// at the digits JSON kept: all of a whole number, but only about sixteen
    /// of a number with a fraction, so a caller that has more must send text.
    /// Null is nothing owed.
    ///
    /// This lives here, once, because every calculator that reads an amount from
    /// a request needs the same three rules: a copy per module drifts.
    pub fn from_json(value: &serde_json::Value) -> Result<Self, String> {
        use serde_json::Value;
        match value {
            Value::String(text) => Money::parse(text).map_err(|e| e.0),
            Value::Number(number) => Money::from_number(number).map_err(|e| e.0),
            Value::Null => Ok(Money::zero()),
            other => Err(format!("expected an amount, found {other}")),
        }
    }

    /// An amount from an exact decimal.
    pub(crate) fn from_decimal(value: BigDecimal) -> Self {
        Money(value)
    }

    /// The underlying decimal, for callers that need bigdecimal directly.
    pub fn as_decimal(&self) -> &BigDecimal {
        &self.0
    }

    /// Escape hatch for reporting code that still expects a float. This is
    /// lossy above ~15 significant digits by definition of the type.
    pub fn to_f64_lossy(&self) -> f64 {
        self.0.to_f64().unwrap_or(f64::NAN)
    }

    /// Render with a fixed number of decimals, rounding half to even. Unlike
    /// the decimal's own `Display`, trailing zeros are kept, so a report
    /// column never mixes "0" with "0.00".
    pub fn to_fixed(&self, scale: i64) -> String {
        format!("{:.*}", scale.max(0) as usize, self.round(scale).0)
    }

    /// All the digits, with at least two decimal places: `5.00`, and `0.005`.
    pub fn to_every_place(&self) -> String {
        self.to_fixed(self.0.normalized().fractional_digit_count().max(2))
    }

    /// To so many decimals, with a half going away from zero, as banks do when they change money.
    pub fn round_half_up(&self, scale: i64) -> Money {
        Money(
            self.0
                .with_scale_round(scale, bigdecimal::RoundingMode::HalfUp),
        )
    }

    /// Round to `scale` decimals using banker's rounding, matching the
    /// `py_round` helper used everywhere else in the workspace.
    pub fn round(&self, scale: i64) -> Self {
        if scale <= 0 {
            return Money(self.0.with_scale_round(0, RoundingMode::HalfEven));
        }
        Money(self.0.with_scale_round(scale, RoundingMode::HalfEven))
    }

    /// Absolute value.
    /// Drop the fraction toward zero, the way Python's `int()` does. A share count
    /// from the treasury-stock method is truncated, not rounded.
    pub fn truncate(&self) -> Self {
        // `with_scale_round(0, Down)` truncates toward zero, which is what
        // Python's int() does for a positive share count
        Money(self.0.with_scale_round(0, RoundingMode::Down))
    }

    pub fn abs(&self) -> Self {
        Money(self.0.abs())
    }

    /// Negation helper for readable call sites.
    pub fn negate(&self) -> Self {
        Money(-self.0.clone())
    }

    /// True when the amount is exactly zero.
    /// The amount, or zero when it is negative. `max(0, x)` in one call.
    pub fn max_zero(&self) -> Self {
        if self.is_negative() {
            Money::zero()
        } else {
            self.clone()
        }
    }

    pub fn is_zero(&self) -> bool {
        self.0 == zero_dec()
    }

    /// True when the amount is strictly below zero.
    pub fn is_negative(&self) -> bool {
        self.0 < zero_dec()
    }

    /// Multiply by a rate expressed as a fraction (`0.075` = 7.5%) and round
    /// the product to `scale` decimals.
    pub fn percentage(&self, rate: &Money, scale: i64) -> Self {
        self.times(rate).round(scale)
    }

    /// Effective tax/interest rate in percent, rounded, with the zero-guard
    /// the Python services use (a zero denominator yields zero, not an
    /// error and not infinity).
    pub fn ratio_pct(&self, denominator: &Money, scale: i64) -> Self {
        if denominator.is_zero() {
            Money::zero().round(scale)
        } else {
            (self.over(denominator) * Money::from_i64(100)).round(scale)
        }
    }

    /// Exact addition.
    pub fn plus(&self, other: &Money) -> Self {
        Money(&self.0 + &other.0)
    }

    /// Exact subtraction.
    pub fn minus(&self, other: &Money) -> Self {
        Money(&self.0 - &other.0)
    }

    /// Exact multiplication. The scale is the sum of the operands' scales, so
    /// no digit is discarded; round afterwards when a report scale is needed.
    pub fn times(&self, other: &Money) -> Self {
        Money(&self.0 * &other.0)
    }

    /// Division carried to 34 significant decimals before any rounding, so a
    /// third of a large principal keeps every cent that exists.
    pub fn over(&self, other: &Money) -> Self {
        if other.is_zero() {
            return Money::zero();
        }
        Money((&self.0 / &other.0).with_scale_round(34, RoundingMode::HalfEven))
    }

    /// Raise to a whole power, exactly.
    ///
    /// Used for compounding and discounting: `(1 + 0.1)` raised to the fifth year is the decimal
    /// 1.61051, not a float's approximation of it, so a projected revenue keeps its cents however
    /// many years the projection runs.
    pub fn pow(&self, exponent: u32) -> Self {
        let mut result = Money::from_i64(1);
        let mut base = self.clone();
        let mut power = exponent;
        while power > 0 {
            if power & 1 == 1 {
                result = result.times(&base);
            }
            power >>= 1;
            if power > 0 {
                base = base.times(&base);
            }
        }
        result
    }

    /// The same, with no more digits that count than this. One that has fewer stays exactly as it is.
    ///
    /// It is for a sum that multiplies again and again. Its digits would otherwise grow without an end.
    pub fn at_most_digits(&self, digits: u64) -> Self {
        match std::num::NonZeroU64::new(digits) {
            Some(most) if self.0.digits() > digits => {
                Money(self.0.with_precision_round(most, RoundingMode::HalfEven))
            }
            _ => self.clone(),
        }
    }

    /// The square root to 34 places, or nothing for a negative number.
    pub fn square_root(&self) -> Option<Self> {
        let root = self.0.sqrt()?;
        Some(Money(root.with_scale_round(34, RoundingMode::HalfEven)))
    }

    /// Sum a collection exactly, without the accumulation error a float fold
    /// introduces on long ledgers.
    pub fn sum<'a, I: IntoIterator<Item = &'a Money>>(items: I) -> Self {
        items.into_iter().fold(Money::zero(), |acc, m| acc.plus(m))
    }

    /// Split an amount across weights so that the parts add back to the amount, rounded to `scale`, to the last minor
    /// unit. Every share is first rounded toward zero; the units still undistributed go one each to the largest
    /// fractional remainders, ties broken by position. Among remainders of exactly half a unit an odd share goes before an
    /// even one, as banker's rounding would have it. A negative amount splits exactly as the positive one does, with the
    /// sign put back. Negative weights are treated as zero, and weights that are all zero split the amount evenly.
    pub fn allocate(&self, weights: &[Money], scale: i64) -> Vec<Money> {
        if weights.is_empty() {
            return Vec::new();
        }
        let scale = scale.max(0);
        let (target, _) = self
            .0
            .with_scale_round(scale, RoundingMode::HalfEven)
            .into_bigint_and_scale();
        let units = target.magnitude();

        // whole-number weights in the same proportions, so that no quota is ever an approximation
        let finest = weights
            .iter()
            .map(|weight| weight.0.fractional_digit_count())
            .max()
            .unwrap_or(0);
        let mut whole: Vec<BigUint> = weights
            .iter()
            .map(|weight| {
                let (digits, _) = weight.0.with_scale(finest).into_bigint_and_scale();
                digits.to_biguint().unwrap_or_default()
            })
            .collect();
        let mut weight_total: BigUint = whole.iter().sum();
        if weight_total == BigUint::default() {
            whole = vec![BigUint::from(1_u8); weights.len()];
            weight_total = BigUint::from(weights.len());
        }

        let mut shares = Vec::with_capacity(whole.len());
        let mut remainders = Vec::with_capacity(whole.len());
        for (position, weight) in whole.iter().enumerate() {
            let quota = units * weight;
            let share = &quota / &weight_total;
            let remainder = quota % &weight_total;
            let odd_half = share.bit(0) && &remainder + &remainder == weight_total;
            shares.push(share);
            remainders.push((remainder, odd_half, position));
        }

        // the remainders add up to `spare` whole units and each is below one unit, so there are always fewer spare units
        // than positions and no position takes two
        let spare = units - shares.iter().sum::<BigUint>();
        let spare = spare.to_usize().unwrap_or(remainders.len());
        remainders.sort_by(|a, b| (&b.0, b.1, a.2).cmp(&(&a.0, a.1, b.2)));
        for (_, _, position) in remainders.iter().take(spare) {
            shares[*position] += 1_u8;
        }
        shares
            .into_iter()
            .map(|share| {
                let signed = BigInt::from_biguint(target.sign(), share);
                Money(BigDecimal::new(signed, scale))
            })
            .collect()
    }
}

/// An exact BigDecimal zero.
fn zero_dec() -> BigDecimal {
    BigDecimal::from(0)
}

/// Every digit, however many there are. The decimal's own `Display` changes to
/// `1E+20` or `1E-7` for some amounts, and a person must never be shown that.
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_zero() {
            return f.write_str("0");
        }
        self.0.write_plain_string(f)
    }
}

impl FromStr for Money {
    type Err = MoneyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Money::parse(s)
    }
}

/// For an amount in an answer: two decimal places, as text. Use it with `#[serde(serialize_with = "two_places")]`.
pub fn two_places<S: Serializer>(amount: &Money, out: S) -> Result<S::Ok, S::Error> {
    out.serialize_str(&amount.to_fixed(2))
}

/// The same, and more places when the amount has them. For answers that are not rounded, such as a price of 0.005.
pub fn every_place<S: Serializer>(amount: &Money, out: S) -> Result<S::Ok, S::Error> {
    out.serialize_str(&amount.to_every_place())
}

impl Serialize for Money {
    /// Always a string, never a JSON number: the whole point of the type is
    /// that no consumer re-parses it as a binary float.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Money {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = serde_json::Value::deserialize(deserializer)?;
        match &raw {
            serde_json::Value::String(s) => Money::parse(s).map_err(serde::de::Error::custom),
            serde_json::Value::Number(n) => Money::from_number(n).map_err(serde::de::Error::custom),
            other => Err(serde::de::Error::custom(format!(
                "amount must be a string or number, got {other}"
            ))),
        }
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, rhs: Money) -> Money {
        Money(&self.0 + &rhs.0)
    }
}

impl<'a> Add<&'a Money> for &'a Money {
    type Output = Money;
    fn add(self, rhs: &'a Money) -> Money {
        Money(&self.0 + &rhs.0)
    }
}

impl Sub for Money {
    type Output = Money;
    fn sub(self, rhs: Money) -> Money {
        Money(&self.0 - &rhs.0)
    }
}

impl<'a> Sub<&'a Money> for &'a Money {
    type Output = Money;
    fn sub(self, rhs: &'a Money) -> Money {
        Money(&self.0 - &rhs.0)
    }
}

impl Mul for Money {
    type Output = Money;
    fn mul(self, rhs: Money) -> Money {
        Money(&self.0 * &rhs.0)
    }
}

impl<'a> Mul<&'a Money> for &'a Money {
    type Output = Money;
    fn mul(self, rhs: &'a Money) -> Money {
        Money(&self.0 * &rhs.0)
    }
}

impl Div for Money {
    type Output = Money;
    fn div(self, rhs: Money) -> Money {
        Money(&self.0 / &rhs.0)
    }
}

impl Neg for Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money(-self.0)
    }
}

impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::zero(), |acc, m| acc.plus(&m))
    }
}

impl PartialEq<BigDecimal> for Money {
    fn eq(&self, other: &BigDecimal) -> bool {
        &self.0 == other
    }
}

impl PartialOrd<BigDecimal> for Money {
    fn partial_cmp(&self, other: &BigDecimal) -> Option<Ordering> {
        self.0.partial_cmp(other)
    }
}

/// Reads an amount out of a JSON payload. Every port that takes money off the wire
/// came with its own copy of this; the copies disagreed only in wording, so they live
/// here now and the crates import it.
pub fn amount_of(value: Option<&serde_json::Value>) -> Result<Money, String> {
    use serde_json::Value;
    match value {
        Some(Value::String(text)) => Money::parse(text).map_err(|e| e.0),
        Some(Value::Number(number)) => Money::from_number(number).map_err(|e| e.0),
        Some(Value::Null) | None => Ok(Money::zero()),
        Some(other) => Err(format!("expected an amount, found {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_amount_with_more_digits_is_shortened() {
        let short = |text: &str| Money::parse(text).unwrap().at_most_digits(3);
        assert_eq!(short("1.23"), Money::parse("1.23").unwrap());
        assert_eq!(short("0.0012345"), Money::parse("0.00123").unwrap());
        assert_eq!(short("-98765"), Money::parse("-98800").unwrap());
    }

    #[test]
    fn a_half_can_go_away_from_zero() {
        let half_up = |text: &str| Money::parse(text).unwrap().round_half_up(2).to_fixed(2);
        assert_eq!(half_up("2.675"), "2.68");
        assert_eq!(half_up("2.665"), "2.67");
        assert_eq!(half_up("-2.665"), "-2.67");
        assert_eq!(
            half_up("123456789012345678901234.565"),
            "123456789012345678901234.57"
        );
    }

    #[test]
    fn a_square_root_is_worked_out_in_decimals() {
        let root = |text: &str| Money::parse(text).unwrap().square_root();
        assert_eq!(root("2.25"), Some(Money::parse("1.5").unwrap()));
        assert_eq!(
            root("2").unwrap().to_fixed(30),
            "1.414213562373095048801688724210"
        );
        assert_eq!(root("0"), Some(Money::zero()));
        assert_eq!(root("-1"), None);
    }

    fn m(text: &str) -> Money {
        Money::parse(text).expect("valid amount")
    }

    #[test]
    fn an_answer_has_two_places_or_every_place() {
        for (amount, two, every) in [
            ("5", "5.00", "5.00"),
            ("0.005", "0.00", "0.005"),
            ("-1.230", "-1.23", "-1.23"),
            (
                "100000000000000000000",
                "100000000000000000000.00",
                "100000000000000000000.00",
            ),
        ] {
            assert_eq!(m(amount).to_fixed(2), two);
            assert_eq!(m(amount).to_every_place(), every);
        }
    }

    #[test]
    fn a_long_whole_number_in_a_body_keeps_its_last_digit() {
        let body = serde_json::json!({"a": 9_007_199_254_740_993_u64, "b": 1_000_000.0, "c": 0.1});
        for (key, digits) in [("a", "9007199254740993"), ("b", "1000000"), ("c", "0.1")] {
            let read = amount_of(body.get(key)).map(|amount| amount.to_string());
            assert_eq!(read.as_deref(), Ok(digits));
        }
    }

    #[test]
    fn reads_text_exactly_and_numbers_at_the_value_they_carry() {
        let big = "123456789012345678901234567890.123456";
        assert_eq!(
            Money::from_json(&serde_json::json!(big)).map(|m| m.to_fixed(6)),
            Ok(big.into()),
            "a decimal string keeps all thirty-six digits"
        );
        assert_eq!(
            Money::from_json(&serde_json::json!(0.1)).map(|m| m.to_fixed(1)),
            Ok("0.1".into())
        );
        assert_eq!(
            Money::from_json(&serde_json::Value::Null).map(|m| m.to_fixed(2)),
            Ok("0.00".into())
        );
        assert!(Money::from_json(&serde_json::json!("not money")).is_err());
        assert!(Money::from_json(&serde_json::json!(true)).is_err());
    }

    #[test]
    fn keeps_every_digit_of_an_astronomical_amount() {
        // a 60-digit figure, then the same amount with a single unit added:
        // the difference must survive exactly, which no f64 can do
        let huge = m("123456789012345678901234567890123456789012345678901234567890");
        let plus_one = m("123456789012345678901234567890123456789012345678901234567891");
        assert_eq!(plus_one.minus(&huge), Money::from_i64(1));
        // the same two amounts are identical once forced through a float
        assert_eq!(huge.to_f64_lossy(), plus_one.to_f64_lossy());
    }

    #[test]
    fn survives_hyperinflation_and_scientific_notation() {
        let note = m("1e400");
        let other = m("3e399");
        assert_eq!(note.minus(&other), m("7e399"));
        assert!(note.to_f64_lossy().is_infinite());
        // and a 400-digit integer parses without complaint
        let long = "9".repeat(400);
        assert_eq!(m(&long).to_string(), long);
    }

    #[test]
    fn every_digit_of_an_amount_is_written_out() {
        let zeros = |count| "0".repeat(count);
        for (text, written) in [
            ("1e16", format!("1{}", zeros(16))),
            ("-12e2000", format!("-12{}", zeros(2_000))),
            ("0.0000001", "0.0000001".to_string()),
            ("1e-2000", format!("0.{}1", zeros(1_999))),
            ("0e-9", "0".to_string()),
            ("1234567890.50", "1234567890.50".to_string()),
        ] {
            let amount = m(text);
            assert_eq!(amount.to_string(), written);
            assert_eq!(serde_json::json!(amount), serde_json::json!(written));
            assert_eq!(m(&written), amount);
        }
    }

    #[test]
    fn a_long_whole_number_in_json_keeps_its_last_digits() {
        let read = |text: &str| Money::from_json(&serde_json::from_str(text).expect("json"));
        assert_eq!(read("12345678901234567891"), Ok(m("12345678901234567891")));
        assert_eq!(read("-9007199254740993"), Ok(m("-9007199254740993")));
        assert_eq!(read("0.1"), Ok(m("0.1")));
        assert_eq!(
            read("1000000.0").map(|m| m.to_string()),
            Ok("1000000".into())
        );
        assert_eq!(read("1e30").map(|m| m.to_string().len()), Ok(31));
    }

    #[test]
    fn a_short_text_cannot_ask_for_endless_work() {
        for text in [
            "1e-8000000",
            "1e8000000",
            "1e-9223372036854775808",
            "1e9223372036854775807",
            "0e999999999",
        ] {
            assert!(Money::parse(text).is_err(), "{text}");
        }
        // what is written out in full is still taken, however long
        let long = format!("0.{}1", "0".repeat(200_000));
        assert!(Money::parse(&long).is_ok());
        assert_eq!(m("1e-100000").plus(&m("1")).minus(&m("1")), m("1e-100000"));
    }

    #[test]
    fn sums_a_ledger_without_float_drift() {
        // 0.1 as a float, ten million times, is famously not 1,000,000
        let tenth = m("0.1");
        let total = Money::sum(std::iter::repeat_n(&tenth, 1_000_000));
        assert_eq!(total.to_fixed(1), "100000.0");
        // the float route drifts
        let float_total: f64 = std::iter::repeat_n(0.1_f64, 1_000_000).sum();
        assert!((float_total - 100_000.0).abs() > 1e-6);
    }

    #[test]
    fn rounds_half_to_even_like_python() {
        assert_eq!(m("2.675").round(2).to_fixed(2), "2.68");
        assert_eq!(m("0.125").round(2).to_fixed(2), "0.12");
        assert_eq!(m("2.5").round(0).to_fixed(0), "2");
        assert_eq!(m("3.5").round(0).to_fixed(0), "4");
        assert_eq!(m("-2.675").round(2).to_fixed(2), "-2.68");
    }

    #[test]
    fn allocation_never_loses_a_minor_unit() {
        let total = m("100.00");
        let weights = vec![m("1"), m("1"), m("1")];
        let parts = total.allocate(&weights, 2);
        assert_eq!(parts.len(), 3);
        assert_eq!(Money::sum(&parts).to_fixed(2), "100.00");
        // equal remainders resolve by position, so the spare unit lands on
        // the first part
        assert_eq!(parts[0].to_fixed(2), "33.34");
        assert_eq!(parts[1].to_fixed(2), "33.33");
        assert_eq!(parts[2].to_fixed(2), "33.33");
    }

    #[test]
    fn allocation_handles_large_and_uneven_weights() {
        let total = m("123456789012345678901.55");
        let weights = vec![m("0.6"), m("0.25"), m("0.15")];
        let parts = total.allocate(&weights, 2);
        assert_eq!(Money::sum(&parts).to_fixed(2), "123456789012345678901.55");
        assert_eq!(parts[0].to_fixed(2), "74074073407407407340.93");
        assert_eq!(parts[1].to_fixed(2), "30864197253086419725.39");
        assert_eq!(parts[2].to_fixed(2), "18518518351851851835.23");
    }

    #[test]
    fn allocation_with_no_weights_splits_evenly() {
        let parts = m("10").allocate(&[Money::zero(), Money::zero()], 2);
        assert_eq!(parts[0].to_fixed(2), "5.00");
        assert_eq!(parts[1].to_fixed(2), "5.00");
        let odd = m("100.01").allocate(&[Money::zero(), Money::zero()], 2);
        assert_eq!(Money::sum(&odd).to_fixed(2), "100.01");
        assert_eq!(odd[0].to_fixed(2), "50.01");
        assert_eq!(odd[1].to_fixed(2), "50.00");
    }

    /// Every amount here either never returned or did not add back while shares were rounded to the nearest unit.
    #[test]
    fn allocation_finishes_when_nearest_rounding_would_overshoot() {
        let even = |total: &str, parts: usize, scale: i64| -> Vec<String> {
            m(total)
                .allocate(&vec![Money::from_i64(1); parts], scale)
                .iter()
                .map(|part| part.to_fixed(scale))
                .collect()
        };
        assert_eq!(even("2", 3, 0), ["1", "1", "0"]);
        assert_eq!(even("5", 3, 0), ["2", "2", "1"]);
        assert_eq!(even("-1", 3, 0), ["-1", "0", "0"]);
        assert_eq!(even("-2", 3, 0), ["-1", "-1", "0"]);

        let months = even("200.00", 12, 2);
        assert_eq!(months[..8], ["16.67"; 8]);
        assert_eq!(months[8..], ["16.66"; 4]);

        let unweighted = m("3").allocate(&[Money::zero(), Money::zero()], 0);
        assert_eq!(unweighted, [m("2"), m("1")]);
    }

    #[test]
    fn allocation_breaks_an_exact_half_the_way_bankers_rounding_does() {
        // quotas of 0.5 and 1.5, in either order: the odd share takes the spare unit
        assert_eq!(m("2").allocate(&[m("1"), m("3")], 0), [m("0"), m("2")]);
        assert_eq!(m("2").allocate(&[m("3"), m("1")], 0), [m("2"), m("0")]);
        // 0.5 and 0.5: nothing tells them apart but their position
        assert_eq!(m("1").allocate(&[m("1"), m("1")], 0), [m("1"), m("0")]);
    }

    #[test]
    fn allocation_conserves_and_stays_within_a_unit_of_the_quota() {
        let recipients = 4_u32;
        for total in 0..=20_i64 {
            for code in 0..4_i64.pow(recipients) {
                let weights: Vec<i64> = (0..recipients)
                    .map(|position| code / 4_i64.pow(position) % 4)
                    .collect();
                let weight_total: i64 = weights.iter().sum();
                if weight_total == 0 {
                    continue;
                }
                let exact: Vec<Money> = weights.iter().map(|w| Money::from_i64(*w)).collect();
                let parts = Money::from_i64(total).allocate(&exact, 0);
                assert_eq!(Money::sum(&parts), Money::from_i64(total));
                let mirrored: Vec<Money> = Money::from_i64(-total)
                    .allocate(&exact, 0)
                    .iter()
                    .map(Money::negate)
                    .collect();
                assert_eq!(mirrored, parts, "{total} over {weights:?}");
                for (part, weight) in parts.iter().zip(&weights) {
                    let part: i64 = part.to_fixed(0).parse().expect("a whole number");
                    assert!(
                        (part * weight_total - total * weight).abs() < weight_total,
                        "{total} over {weights:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn negative_weights_are_treated_as_zero() {
        let parts = m("50").allocate(&[m("-5"), m("5")], 2);
        assert_eq!(parts[0].to_fixed(2), "0.00");
        assert_eq!(parts[1].to_fixed(2), "50.00");
    }

    #[test]
    fn percentages_and_python_zero_guards() {
        let principal = m("1000000000000000000.00");
        let rate = m("0.075");
        assert_eq!(
            principal.percentage(&rate, 2).to_fixed(2),
            "75000000000000000.00"
        );
        assert_eq!(m("5").ratio_pct(&Money::zero(), 4).to_fixed(4), "0.0000");
        assert_eq!(m("5").ratio_pct(&m("8"), 4).to_fixed(4), "62.5000");
    }

    #[test]
    fn division_keeps_cents_on_large_principals() {
        let principal = m("999999999999999999999.99");
        let third = principal.over(&Money::from_i64(3));
        let back = third.times(&Money::from_i64(3));
        // within one minor unit of the principal, which is all a third can be
        let drift = back.minus(&principal).abs();
        // a third of 21 digits of cents cannot come back exactly, so allow a
        // single minor unit of drift and no more
        assert!(drift <= m("0.01"));
        assert!(drift <= m("1"));
    }

    #[test]
    fn serde_round_trips_exactly_as_a_string() {
        let amount = m("79228162514264337593543950336.01");
        let json = serde_json::to_string(&amount).expect("serialises");
        assert_eq!(json, "\"79228162514264337593543950336.01\"");
        let back: Money = serde_json::from_str(&json).expect("deserialises");
        assert_eq!(back, amount);
        // a bare number in the JSON is accepted too
        let from_number: Money = serde_json::from_str("1234.56").expect("number accepted");
        assert_eq!(from_number.to_fixed(2), "1234.56");
        // and so is a very large exponent written as a string
        let scientific: Money = serde_json::from_str("\"1e60\"").expect("exponent accepted");
        // exponents survive the trip intact
        let again: Money =
            serde_json::from_str(&serde_json::to_string(&scientific).unwrap()).unwrap();
        assert_eq!(again, scientific);
        assert_eq!(
            scientific.plus(&Money::from_i64(-1)).to_fixed(0),
            "9".repeat(60)
        );
    }

    #[test]
    fn readme_example_holds() {
        let balance = m("123456789012345678901234567890.55");
        let rate = m("0.075");
        let interest = balance.percentage(&rate, 2);
        assert_eq!(interest.to_fixed(2), "9259259175925925917592592591.79");
        // dividing and rounding each third independently loses a cent; the
        // allocator keeps the total whole
        let weights = [Money::from_i64(1), Money::from_i64(1), Money::from_i64(1)];
        let parts = interest.allocate(&weights, 2);
        assert_eq!(Money::sum(&parts).to_fixed(2), interest.to_fixed(2));
        assert_eq!(parts[0].to_fixed(2), "3086419725308641972530864197.27");
    }

    #[test]
    fn rejects_non_finite_and_garbage() {
        assert!(Money::from_f64_shortest(f64::NAN).is_err());
        assert!(Money::from_f64_shortest(f64::INFINITY).is_err());
        assert!(Money::parse("twelve").is_err());
        assert!(Money::parse("").is_err());
    }

    #[test]
    fn float_bridge_uses_the_shortest_form() {
        assert_eq!(Money::from_f64_shortest(0.1).unwrap().to_fixed(2), "0.10");
        assert_eq!(
            Money::from_f64_shortest(-12.345).unwrap().to_fixed(3),
            "-12.345"
        );
        assert_eq!(
            Money::from_f64_shortest(1e-9).unwrap().to_fixed(9),
            "0.000000001"
        );
    }

    #[test]
    fn comparisons_and_negation() {
        assert!(m("2") > m("1.999999999999999999999"));
        assert_eq!(m("-5").abs(), m("5"));
        assert_eq!(m("5").negate(), m("-5"));
        assert!(m("-0.01").is_negative());
        assert!(!Money::zero().is_negative());
        assert!(Money::zero().is_zero());
    }
}
