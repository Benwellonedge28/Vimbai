//! financial-forecasting-service: project a metric forward from its history.
//!
//! Three paths. Fewer than three observations gives a naive repeat of the last
//! value. `auto` fits a least-squares line and only uses it when R² clears 0.7,
//! falling back to exponential smoothing (alpha 0.3). Both paths band the
//! forecast at 1.96 standard errors.
//!
//! PYTHON QUIRK: the exponential branch extrapolates from a percentage change
//! between the first and last smoothed value, spread evenly across the horizon,
//! so its growth rate and its forecast are two different pictures of the same
//! history. Preserved, band and all.
use serde::{Deserialize, Serialize};
use vimbai_common::Money;

use crate::{hundredths, percent_of};

/// How much the newest value counts, in hundredths.
const ALPHA: i64 = 30;
/// How many standard errors wide the band is on either side, in hundredths.
const Z: i64 = 196;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ForecastRequest {
    #[serde(default)]
    pub company_id: String,
    #[serde(default)]
    pub metric_name: String,
    #[serde(default)]
    pub historical_values: Vec<Money>,
    #[serde(default = "default_periods")]
    pub periods_ahead: usize,
    #[serde(default = "default_method")]
    pub method: String,
}

fn default_periods() -> usize {
    4
}

fn default_method() -> String {
    "auto".to_string()
}

/// Every figure is rounded: two decimal places, and four for how well the line fits.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ForecastResult {
    pub id: String,
    pub company_id: String,
    pub metric_name: String,
    pub forecast: Vec<Money>,
    pub method_used: String,
    pub confidence_interval_lower: Vec<Money>,
    pub confidence_interval_upper: Vec<Money>,
    pub trend: String,
    pub growth_rate: Money,
    pub r_squared: Money,
}

/// A straight line through the values, by the method of least squares.
struct Line {
    slope: Money,
    start: Money,
    /// How well it fits, from 0 to 1.
    r_squared: Money,
    /// The squares of what the line misses, added up.
    missed: Money,
}

fn whole(number: usize) -> Money {
    Money::from_u64(number as u64)
}

/// Needs at least two values; with fewer, every division is by nothing and the line lies at zero.
fn linear_regression(values: &[Money]) -> Line {
    let n = whole(values.len());
    let mut x_sum = Money::zero();
    let mut x2_sum = Money::zero();
    let mut xy_sum = Money::zero();
    for (i, value) in values.iter().enumerate() {
        let x = whole(i);
        x_sum = x_sum.plus(&x);
        x2_sum = x2_sum.plus(&x.times(&x));
        xy_sum = xy_sum.plus(&x.times(value));
    }
    let y_sum = Money::sum(values);
    let below = n.times(&x2_sum).minus(&x_sum.times(&x_sum));
    let slope = n.times(&xy_sum).minus(&x_sum.times(&y_sum)).over(&below);
    let start = y_sum.minus(&slope.times(&x_sum)).over(&n);

    let mean = y_sum.over(&n);
    let mut missed = Money::zero();
    let mut spread = Money::zero();
    for (i, value) in values.iter().enumerate() {
        let off = value.minus(&slope.times(&whole(i)).plus(&start));
        missed = missed.plus(&off.times(&off));
        let away = value.minus(&mean);
        spread = spread.plus(&away.times(&away));
    }
    let r_squared = if spread.is_zero() {
        Money::zero()
    } else {
        Money::from_i64(1).minus(&missed.over(&spread))
    };
    Line {
        slope,
        start,
        r_squared,
        missed,
    }
}

fn exponential_smoothing(values: &[Money]) -> Vec<Money> {
    let newest = hundredths(ALPHA);
    let rest = Money::from_i64(1).minus(&newest);
    let mut result: Vec<Money> = Vec::with_capacity(values.len());
    for value in values {
        let next = match result.last() {
            None => value.clone(),
            Some(before) => newest.times(value).plus(&rest.times(before)),
        };
        result.push(next);
    }
    result
}

fn trend_of(from: &Money, to: &Money) -> String {
    if to > from {
        "increasing".to_string()
    } else if to < from {
        "decreasing".to_string()
    } else {
        "stable".to_string()
    }
}

/// The band around a forecast. `missed` is the sum of the squares of what the method missed, over `free` values.
fn band(forecast: &[Money], missed: &Money, free: usize) -> (Vec<Money>, Vec<Money>) {
    let error = missed.over(&whole(free.max(1))).square_root();
    let reach = error.unwrap_or_default().times(&hundredths(Z));
    let lower = forecast.iter().map(|value| value.minus(&reach)).collect();
    let upper = forecast.iter().map(|value| value.plus(&reach)).collect();
    (lower, upper)
}

pub fn forecast_metric(req: &ForecastRequest, report_id: &str) -> ForecastResult {
    let values = &req.historical_values;
    let n = values.len();
    let mut result = ForecastResult {
        id: report_id.to_string(),
        company_id: req.company_id.clone(),
        metric_name: req.metric_name.clone(),
        ..Default::default()
    };
    let rounded = |values: Vec<Money>| values.iter().map(|value| value.round(2)).collect();

    if n < 3 {
        let repeat = values.last().cloned().unwrap_or_default();
        result.forecast = rounded(vec![repeat; req.periods_ahead]);
        result.method_used = "naive".to_string();
        result.confidence_interval_lower = vec![Money::zero(); req.periods_ahead];
        result.confidence_interval_upper = vec![Money::zero(); req.periods_ahead];
        result.trend = "insufficient_data".to_string();
        return result;
    }

    let line = linear_regression(values);
    let linear = if req.method == "auto" || req.method.is_empty() {
        line.r_squared > hundredths(70)
    } else {
        req.method == "linear"
    };
    result.method_used = match (linear, req.method.as_str()) {
        (true, _) => "linear".to_string(),
        (false, "auto" | "") => "exponential".to_string(),
        (false, named) => named.to_string(),
    };

    let (forecast, (lower, upper)) = if linear {
        let forecast: Vec<Money> = (0..req.periods_ahead)
            .map(|i| line.slope.times(&whole(n + i)).plus(&line.start))
            .collect();
        result.growth_rate = percent_of(&line.slope, &line.start).round(2);
        result.trend = trend_of(&Money::zero(), &line.slope);
        result.r_squared = line.r_squared.round(4);
        let band = band(&forecast, &line.missed, n - 2);
        (forecast, band)
    } else {
        let smoothed = exponential_smoothing(values);
        let (first, last) = (smoothed[0].clone(), smoothed[n - 1].clone());
        let one = Money::from_i64(1);
        let size = if first.abs() > one {
            first.abs()
        } else {
            one.clone()
        };
        let change = last.minus(&first);
        let forecast: Vec<Money> = (0..req.periods_ahead)
            .map(|i| {
                let part = change.times(&whole(i + 1)).over(&size.times(&whole(n)));
                last.times(&one.plus(&part))
            })
            .collect();
        result.growth_rate = percent_of(&change, &first).round(2);
        result.trend = trend_of(&first, &last);
        let missed: Vec<Money> = values
            .iter()
            .zip(&smoothed)
            .map(|(value, smooth)| value.minus(smooth))
            .map(|off| off.times(&off))
            .collect();
        let band = band(&forecast, &Money::sum(&missed), n - 1);
        (forecast, band)
    };
    result.forecast = rounded(forecast);
    result.confidence_interval_lower = rounded(lower);
    result.confidence_interval_upper = rounded(upper);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn request(values: Vec<Money>, method: &str) -> ForecastRequest {
        ForecastRequest {
            company_id: "c1".to_string(),
            metric_name: "revenue".to_string(),
            historical_values: values,
            periods_ahead: 2,
            method: method.to_string(),
        }
    }

    #[test]
    fn short_histories_repeat_the_last_value() {
        let result = forecast_metric(&request(vec![m("10"), m("12")], "auto"), "id");
        assert_eq!(result.method_used, "naive");
        assert_eq!(result.forecast, vec![m("12"), m("12")]);
        assert_eq!(result.confidence_interval_lower, vec![m("0"), m("0")]);
        assert_eq!(result.trend, "insufficient_data");
        assert_eq!(result.r_squared, m("0"));
    }

    #[test]
    fn a_clean_line_is_fitted_with_its_r_squared() {
        // a perfect straight line makes R² one, so auto picks the line
        let result = forecast_metric(
            &request(vec![m("10"), m("20"), m("30"), m("40")], "auto"),
            "id",
        );
        assert_eq!(result.method_used, "linear");
        assert_eq!(result.r_squared, m("1"));
        assert_eq!(result.forecast, vec![m("50"), m("60")]);
        assert_eq!(result.trend, "increasing");
        // slope over intercept: 10 / 10 * 100
        assert_eq!(result.growth_rate, m("100"));
    }

    #[test]
    fn a_noisy_history_falls_back_to_smoothing() {
        let result = forecast_metric(
            &request(vec![m("10"), m("40"), m("15"), m("45")], "auto"),
            "id",
        );
        assert_eq!(result.method_used, "exponential");
        // the smoothed series is 10, 19, 17.8, 25.96, and the 159.6% gap between
        // its ends is spread over the horizon
        assert_eq!(result.forecast, vec![m("36.32"), m("46.68")]);
        assert_eq!(
            result.confidence_interval_lower,
            vec![m("4.08"), m("14.44")]
        );
        assert_eq!(
            result.confidence_interval_upper,
            vec![m("68.55"), m("78.91")]
        );
        assert_eq!(result.growth_rate, m("159.6"));
        assert_eq!(result.trend, "increasing");
    }

    #[test]
    fn an_explicit_method_is_honoured() {
        let result = forecast_metric(&request(vec![m("10"), m("20"), m("30")], "linear"), "id");
        assert_eq!(result.method_used, "linear");
        let smoothed = forecast_metric(
            &request(vec![m("10"), m("20"), m("30")], "exponential"),
            "id",
        );
        assert_eq!(smoothed.method_used, "exponential");
    }

    #[test]
    fn a_flat_history_is_stable_with_a_zero_band() {
        let result = forecast_metric(&request(vec![m("5"), m("5"), m("5")], "linear"), "id");
        assert_eq!(result.trend, "stable");
        assert_eq!(result.forecast, vec![m("5"), m("5")]);
        assert_eq!(result.growth_rate, m("0"));
        assert_eq!(result.confidence_interval_upper, vec![m("5"), m("5")]);
    }

    #[test]
    fn a_declining_line_reads_decreasing() {
        let result = forecast_metric(
            &request(vec![m("40"), m("30"), m("20"), m("10")], "linear"),
            "id",
        );
        assert_eq!(result.trend, "decreasing");
        assert_eq!(result.forecast, vec![m("0"), m("-10")]);
        assert_eq!(result.growth_rate, m("-25"));
    }
}
