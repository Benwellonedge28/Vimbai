#![forbid(unsafe_code)]
//! audit-sampling-service: the sample an auditor draws from a population.
//!
//! A sample is answered and forgotten - the shipped service kept nothing - so this module holds no records and
//! needs no store.
//!
//! Behaviours kept as shipped, each pinned by a test:
//!
//! * the confidence factor is 1.645 for ninety per cent, 1.96 for ninety-five and 2.576 for ninety-nine. A confidence in
//!   between takes the factor of the next one up, so that a sample is never smaller than it should be;
//! * an attribute sample takes half of the items to be wrong, which is the most careful guess. A value sample takes the
//!   expected error rate. Both are `factor^2 * p * (1 - p) / tolerance^2`, made smaller for a small population, and
//!   rounded up. A value sample is never smaller than thirty items, and no sample is larger than the population;
//! * a stratified draw takes half of the sample from the high risks (seventy and above), thirty-five per cent from the
//!   medium ones (forty and above) and the rest from the low ones. What a band cannot fill is taken from the next;
//! * a draw is random from a stated seed, and the same seed draws the same items;
//! * the interval is the population over the sample, and the margin of error is the one the drawn sample really has;
//! * a figure that is missing or cannot be read is refused by name.
//!
//! Until 2026-12-27 a value sample was worked out upside down, a stratified one took whole bands in order, the margin was
//! always half of the tolerance, and ninety-five per cent was reported as 9500%.

use serde_json::{json, Value};
use vimbai_common::figures::{ratio, text_or_null};
use vimbai_common::Money;

/// `units` thousandths.
fn thousandths(units: i64) -> Money {
    Money::from_i64(units).over(&Money::from_i64(1000))
}

/// The factor a stated confidence, in hundredths, earns.
pub fn confidence_factor(confidence_level: &Money) -> Money {
    thousandths(if *confidence_level > Money::from_i64(95) {
        2576
    } else if *confidence_level > Money::from_i64(90) {
        1960
    } else {
        1645
    })
}

/// The part of the items a method takes to be wrong.
fn wrong_part(expected: &Money, method: &str) -> Money {
    if method == "attribute" {
        thousandths(500)
    } else {
        expected.clone()
    }
}

/// The sample size a method and a population earn.
pub fn sample_size(
    population: usize,
    expected: &Money,
    tolerable: &Money,
    confidence: &Money,
    method: &str,
) -> usize {
    let factor = confidence_factor(confidence);
    let one = Money::from_i64(1);
    let wrong = wrong_part(expected, method);
    let everyone = Money::from_u64(population as u64);
    let least = if method == "attribute" { 0 } else { 30 };
    let endless = factor
        .times(&factor)
        .times(&wrong)
        .times(&one.minus(&wrong));
    // endless / tolerance^2 is the size for a population without end; this is that size over 1 + (size - 1) / population,
    // with every division left to the last
    let square = tolerable.times(tolerable);
    let below = square.times(&everyone).plus(&endless).minus(&square);
    let size = ratio(&endless.times(&everyone), &below).unwrap_or_else(Money::zero);
    rounded_up(&size).max(least).min(population)
}

/// The next whole number, or the number itself when it is whole.
fn rounded_up(size: &Money) -> usize {
    let whole = size.truncate();
    let whole = if whole < *size {
        whole.plus(&Money::from_i64(1))
    } else {
        whole
    };
    whole.to_fixed(0).parse().unwrap_or(usize::MAX)
}

/// The margin of error the sample that was drawn really has.
fn margin(population: usize, drawn: usize, wrong: &Money, confidence: &Money) -> Option<Money> {
    let one = Money::from_i64(1);
    let (all, drawn) = (
        Money::from_u64(population as u64),
        Money::from_u64(drawn as u64),
    );
    // everything was looked at, so there is nothing left to be wrong about
    if all == drawn && !all.is_zero() {
        return Some(Money::zero());
    }
    let spread = wrong.times(&one.minus(wrong)).times(&all.minus(&drawn));
    let spread = ratio(&spread, &drawn.times(&all.minus(&one)))?;
    Some(confidence_factor(confidence).times(&spread.square_root()?))
}

/// The band a risk score sits in.
pub fn band(risk: u32) -> &'static str {
    if risk >= 70 {
        "high"
    } else if risk >= 40 {
        "medium"
    } else {
        "low"
    }
}

fn amount_of(item: &Value) -> Value {
    item.get("amount").cloned().unwrap_or(Value::Null)
}

/// A risk nobody scored is a medium one.
fn risk_of(item: &Value) -> u32 {
    let risk = item.get("risk_score").and_then(Value::as_u64).unwrap_or(50);
    u32::try_from(risk).unwrap_or(u32::MAX)
}

fn sample_item(item: &Value) -> Value {
    json!({
        "item_id": item.get("item_id").cloned().unwrap_or_else(|| json!("")),
        // the shipped answer called the date `transaction_date` while it read `date` from the population
        "transaction_date": item.get("date").cloned().unwrap_or_else(|| json!("")),
        "amount": amount_of(item),
        "description": item.get("description").cloned().unwrap_or_else(|| json!("")),
        "risk_score": item.get("risk_score").cloned().unwrap_or_else(|| json!(50)),
    })
}

/// A small generator standing in for the shipped `random.sample`: the same seed draws the same items.
struct Draw {
    state: u64,
}

impl Draw {
    fn new(seed: Option<i64>) -> Self {
        let seed = seed.unwrap_or(42);
        Self {
            state: (seed as u64)
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407),
        }
    }

    fn next(&mut self) -> u64 {
        // xorshift64*, chosen because it is short enough to read and does not need a crate
        let mut held = self.state;
        held ^= held >> 12;
        held ^= held << 25;
        held ^= held >> 27;
        self.state = held;
        held.wrapping_mul(2_685_821_657_736_338_717)
    }

    /// `count` distinct positions out of `population`, in the order they were drawn.
    fn draw(&mut self, population: usize, count: usize) -> Vec<usize> {
        let mut picked: Vec<usize> = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        while picked.len() < count.min(population) {
            let position = (self.next() % population as u64) as usize;
            seen.insert(position);
            picked = seen.iter().copied().collect();
        }
        picked
    }
}

/// `POST /sample`: draw the sample.
pub fn draw_sample(payload: &Value) -> Result<Value, String> {
    let population = match payload.get("population") {
        Some(Value::Array(items)) => items.clone(),
        _ => Vec::new(),
    };
    let parameters = payload
        .get("parameters")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let figure = |key: &str| match parameters.get(key) {
        None | Some(Value::Null) => Err(format!("{key} is required")),
        Some(given) => Money::from_json(given).map_err(|why| format!("{key}: {why}")),
    };
    let expected = figure("expected_error_rate")?;
    let tolerable = figure("tolerable_error_rate")?;
    let confidence = match parameters.get("confidence_level") {
        None | Some(Value::Null) => Money::from_i64(95),
        Some(_) => figure("confidence_level")?,
    };
    let one = Money::from_i64(1);
    if expected.is_negative() || expected > one {
        return Err("expected_error_rate must be from zero to one".to_string());
    }
    if confidence <= Money::zero() || confidence >= Money::from_i64(100) {
        return Err("confidence_level must be above zero and below a hundred".to_string());
    }
    let method = parameters
        .get("sampling_method")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    if tolerable <= Money::zero() || tolerable > one {
        // a tolerance of nothing has no sample to give
        return Err("tolerable_error_rate must be above zero and at most one".to_string());
    }

    let size = sample_size(
        population.len(),
        &expected,
        &tolerable,
        &confidence,
        &method,
    );
    let stratify = payload
        .get("stratification")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut draw = Draw::new(payload.get("random_seed").and_then(Value::as_i64));
    let chosen: Vec<Value> = if stratify {
        let bands = ["high", "medium", "low"].map(|wanted| {
            population
                .iter()
                .filter(|item| band(risk_of(item)) == wanted)
                .collect::<Vec<_>>()
        });
        let half = size.div_ceil(2);
        let third = (size * 35).div_ceil(100).min(size - half);
        let mut counts = [half, third, size - half - third];
        for (count, items) in counts.iter_mut().zip(&bands) {
            *count = (*count).min(items.len());
        }
        // what one band cannot fill comes from the next that still has items
        for (place, items) in bands.iter().enumerate() {
            let short = size - counts.iter().sum::<usize>();
            counts[place] += short.min(items.len() - counts[place]);
        }
        bands
            .iter()
            .zip(counts)
            .flat_map(|(items, count)| {
                draw.draw(items.len(), count)
                    .into_iter()
                    .map(|position| sample_item(items[position]))
                    .collect::<Vec<_>>()
            })
            .collect()
    } else {
        draw.draw(population.len(), size)
            .into_iter()
            .filter_map(|position| population.get(position))
            .map(sample_item)
            .collect()
    };

    let interval = ratio(
        &Money::from_u64(population.len() as u64),
        &Money::from_u64(chosen.len() as u64),
    );
    let margin = margin(
        population.len(),
        chosen.len(),
        &wrong_part(&expected, &method),
        &confidence,
    );
    let counted = |wanted: &str| {
        chosen
            .iter()
            .filter(|item| band(risk_of(item)) == wanted)
            .count()
    };
    Ok(json!({
        "audit_id": payload.get("audit_id").cloned().unwrap_or_else(|| json!("")),
        "account_id": payload.get("account_id").cloned().unwrap_or_else(|| json!("")),
        "sample_size": chosen.len(),
        "sample": chosen,
        "stratification_levels": {
            "high": counted("high"),
            "medium": counted("medium"),
            "low": counted("low"),
        },
        "sampling_interval": text_or_null(interval.as_ref(), 2),
        "confidence_level": confidence.to_string(),
        "margin_of_error": text_or_null(margin.as_ref(), 4),
        "statistical_conclusion": format!(
            "Sample of {} items provides {}% confidence",
            chosen.len(),
            confidence
        ),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn population(count: usize) -> Vec<Value> {
        (0..count)
            .map(|index| {
                json!({
                    "item_id": format!("T-{index:03}"),
                    "date": "2026-01-15",
                    "amount": (100 + index).to_string(),
                    "description": format!("Sale {index}"),
                    "risk_score": if index % 3 == 0 { 80 } else if index % 3 == 1 { 50 } else { 20 },
                })
            })
            .collect()
    }

    fn request(count: usize, method: &str, stratify: bool) -> Value {
        json!({
            "audit_id": "A-1",
            "account_id": "ACC-1",
            "population": population(count),
            "parameters": {
                "population_size": count,
                "expected_error_rate": "0.05",
                "tolerable_error_rate": "0.05",
                "confidence_level": 95,
                "sampling_method": method,
            },
            "stratification": stratify,
            "random_seed": 42,
        })
    }

    fn size(
        population: usize,
        expected: &str,
        tolerable: &str,
        confidence: i64,
        method: &str,
    ) -> usize {
        let read = |text: &str| Money::parse(text).expect("a rate");
        sample_size(
            population,
            &read(expected),
            &read(tolerable),
            &Money::from_i64(confidence),
            method,
        )
    }

    #[test]
    fn the_confidence_factor_grows_with_the_confidence() {
        for (level, factor) in [(90, "1.645"), (95, "1.960"), (97, "2.576"), (99, "2.576")] {
            assert_eq!(
                confidence_factor(&Money::from_i64(level)).to_fixed(3),
                factor
            );
        }
    }

    #[test]
    fn an_attribute_sample_is_the_textbook_size() {
        // 1.96^2 * 0.25 / 0.05^2 is 384.16, which is 385 items of a population without end
        assert_eq!(size(1_000_000_000, "0", "0.05", 95, "attribute"), 385);
        // of ten thousand it is 384.16 / (1 + 383.16 / 10000) = 369.98
        assert_eq!(size(10_000, "0", "0.05", 95, "attribute"), 370);
        // and of a hundred, 79.51
        assert_eq!(size(100, "0", "0.05", 95, "attribute"), 80);
    }

    #[test]
    fn a_value_sample_grows_with_the_errors_that_are_expected() {
        // 1.96^2 * 0.05 * 0.95 / 0.05^2 is 72.99, and of a thousand items 68.09
        assert_eq!(size(1_000, "0.05", "0.05", 95, "monetary"), 69);
        assert!(
            size(1_000, "0.2", "0.05", 95, "monetary")
                > size(1_000, "0.05", "0.05", 95, "monetary")
        );
        // a smaller tolerance needs more items
        assert!(
            size(1_000, "0.05", "0.01", 95, "monetary")
                > size(1_000, "0.05", "0.05", 95, "monetary")
        );
        // never fewer than thirty, and never more than there are
        assert_eq!(size(1_000, "0.0001", "0.05", 95, "monetary"), 30);
        assert_eq!(size(12, "0.0001", "0.05", 95, "monetary"), 12);
    }

    #[test]
    fn a_draw_says_what_it_really_found_out() {
        let drawn = draw_sample(&request(100, "attribute", false)).expect("a sample");
        assert_eq!(drawn["sample_size"], json!(80));
        assert_eq!(drawn["sampling_interval"], json!("1.25"));
        // 1.96 * sqrt(0.25 / 80 * 20 / 99)
        assert_eq!(drawn["margin_of_error"], json!("0.0492"));
        assert_eq!(
            drawn["statistical_conclusion"],
            json!("Sample of 80 items provides 95% confidence")
        );
        assert_eq!(drawn["sample"][0]["transaction_date"], json!("2026-01-15"));
    }

    #[test]
    fn a_plain_draw_is_random_but_the_same_seed_draws_the_same_items() {
        let mut small = request(200, "monetary", false);
        small["parameters"]["expected_error_rate"] = json!("0.0001");
        let once = draw_sample(&small).expect("a sample");
        let twice = draw_sample(&small).expect("a sample");
        assert_eq!(once["sample"], twice["sample"]);
        assert_eq!(once["sample_size"], json!(30));

        small["random_seed"] = json!(7);
        let other = draw_sample(&small).expect("a sample");
        assert_ne!(once["sample"], other["sample"]);
    }

    #[test]
    fn a_stratified_draw_looks_hardest_at_the_high_risks() {
        let mut asked = request(300, "monetary", true);
        asked["parameters"]["expected_error_rate"] = json!("0.0001");
        let drawn = draw_sample(&asked).expect("a sample");
        assert_eq!(drawn["sample_size"], json!(30));
        assert_eq!(
            drawn["stratification_levels"],
            json!({"high": 15, "medium": 11, "low": 4})
        );

        // two high risks cannot fill fifteen places, so the others take them
        let items = asked["population"].as_array_mut().expect("items");
        for (index, item) in items.iter_mut().enumerate() {
            item["risk_score"] = json!(if index < 2 { 90 } else { 10 });
        }
        let drawn = draw_sample(&asked).expect("a sample");
        assert_eq!(
            drawn["stratification_levels"],
            json!({"high": 2, "medium": 0, "low": 28})
        );
    }

    #[test]
    fn a_rate_that_is_missing_or_makes_no_sense_is_refused_by_name() {
        for (key, value) in [
            ("expected_error_rate", Value::Null),
            ("expected_error_rate", json!("1.5")),
            ("tolerable_error_rate", json!("a little")),
            ("confidence_level", json!(100)),
        ] {
            let mut asked = request(10, "monetary", false);
            asked["parameters"][key] = value;
            let refused = draw_sample(&asked).expect_err("refused");
            assert!(refused.starts_with(key), "{refused}");
        }
    }

    #[test]
    fn a_population_with_no_tolerance_is_refused_rather_than_divided_by_zero() {
        let mut request = request(10, "attribute", false);
        request["parameters"]["tolerable_error_rate"] = json!(0);
        assert!(draw_sample(&request).is_err());
    }

    #[test]
    fn an_empty_population_answers_no_sample_and_no_interval() {
        let drawn = draw_sample(&request(0, "monetary", false)).expect("a sample");
        assert_eq!(drawn["sample_size"], json!(0));
        assert_eq!(drawn["sampling_interval"], Value::Null);
        assert_eq!(drawn["margin_of_error"], Value::Null);
        assert_eq!(drawn["sample"], json!([]));
    }

    #[test]
    fn the_bands_are_seventy_and_forty() {
        assert_eq!(band(70), "high");
        assert_eq!(band(69), "medium");
        assert_eq!(band(40), "medium");
        assert_eq!(band(39), "low");
    }
}
