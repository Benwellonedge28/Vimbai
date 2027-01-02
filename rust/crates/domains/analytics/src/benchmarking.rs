#![forbid(unsafe_code)]
//! performance-benchmarking-service: the metrics an industry is measured on, where one Book falls against them, and the
//! peers it is compared with.
//!
//! The comparison is the point, so the ladder that places a Book is kept exactly as the service drew it, including the
//! places where it is generous with itself:
//!
//! * the bands are inclusive at their lower edge, so a figure exactly on the industry top quartile is top quartile and
//!   not merely above average. A Book that matches the leaders is reported as matching them;
//! * each band's span is measured against the NEXT band's edge, in the metric's own size, so a margin of 0.15 between 0.1
//!   and 0.2 is half way as surely as 15 is between 10 and 20. Where two quartiles are the same there is no span, and the
//!   figure stands at the edge of its band;
//! * a metric whose top quartile is the smaller figure, such as days to collect a debt, is one where less is better, and is
//!   read the other way round;
//! * the top band is NOT clamped at a hundred. A Book far above its industry reports a percentile above a hundred, and
//!   that is pinned here rather than capped: capping would make the leaders indistinguishable, and a reader who wants to
//!   know how far ahead the Book is would lose the only number that says so;
//! * the bottom band IS clamped at zero, because a negative percentile says nothing a reader can act on;
//! * a peer figure is accepted for a metric nobody has defined. That looks like a gap and is kept: peers are other
//!   businesses' numbers, often gathered before the metric was written down here, and refusing them would throw away
//!   evidence that arrived first.

use serde_json::{json, Value};

use vimbai_common::figures::{as_sent, ratio, text as text_figure};
use vimbai_common::ids::service_id;
use vimbai_common::money::amount_of;
use vimbai_common::Money;
use vimbai_store::read::{refused, text, whole};
use vimbai_store::{BookScope, Graph, RecordKind, Records, StoreError};

/// A metric an industry is measured on.
pub const METRIC: RecordKind = RecordKind::new("BenchmarkMetric", "OWNS_METRIC");
/// One Book's figure placed against a metric.
pub const RESULT: RecordKind = RecordKind::new("BenchmarkResult", "OWNS_RESULT");
/// Another business's figure on the same metric.
pub const PEER: RecordKind = RecordKind::new("PeerComparison", "OWNS_PEER");

/// The four ways a metric is classified. Anything else is refused by name.
pub const CATEGORIES: [&str; 4] = ["financial", "operational", "customer", "growth"];

fn stamp(payload: &Value) -> Value {
    match payload.get("now") {
        Some(stated) if !stated.is_null() => stated.clone(),
        _ => json!(vimbai_common::clock::moment()),
    }
}

/// Where a figure falls against a metric, as the shipped service placed it.
///
/// The rating is the band the figure landed in and the percentile is its position inside that band. Returned together
/// because they are one answer and splitting them invites the two to disagree.
pub fn place(org: &Money, median: &Money, top: &Money, bottom: &Money) -> (Money, &'static str) {
    if top < bottom {
        // less is better: the same ladder, seen in a mirror
        return climb(
            &org.negate(),
            &median.negate(),
            &top.negate(),
            &bottom.negate(),
        );
    }
    climb(org, median, top, bottom)
}

fn climb(org: &Money, median: &Money, top: &Money, bottom: &Money) -> (Money, &'static str) {
    // how far past an edge, as a part of a band of twenty-five
    let past = |edge: &Money, span: &Money| {
        ratio(&org.minus(edge).times(&Money::from_i64(25)), span).unwrap_or_else(Money::zero)
    };
    let (start, moved, rating) = if org >= top {
        (75, past(top, &top.abs()), "top_quartile")
    } else if org >= median {
        (50, past(median, &top.minus(median)), "above_average")
    } else if org >= bottom {
        (25, past(bottom, &median.minus(bottom)), "average")
    } else {
        (25, past(bottom, &bottom.abs()), "below_average")
    };
    // a negative percentile says nothing a reader can act on, so the floor is zero
    let percentile = Money::from_i64(start).plus(&moved).max_zero();
    // a benchmark is read, not recomputed
    (percentile.round(2), rating)
}

/// A figure somebody has to give.
fn figure(record: &Value, key: &str) -> Result<Money, StoreError> {
    match record.get(key) {
        None | Some(Value::Null) => Err(refused(&format!("{key} is required"))),
        given => amount_of(given).map_err(|why| refused(&format!("{key}: {why}"))),
    }
}

/// `POST /metrics`: define a benchmark metric.
pub fn create_metric(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let category = text(payload, "category");
    if !CATEGORIES.contains(&category.as_str()) {
        return Err(StoreError::BadRequest(format!(
            "Invalid category. Must be one of {CATEGORIES:?}"
        )));
    }
    let median = figure(payload, "industry_median")?;
    let top = figure(payload, "industry_top_quartile")?;
    let bottom = figure(payload, "industry_bottom_quartile")?;
    if (median > top || median < bottom) && (median < top || median > bottom) {
        return Err(refused(
            "The industry median must lie between the top and the bottom quartile.",
        ));
    }
    Records::new(graph, METRIC).create(
        scope,
        &json!({
            "id": if text(payload, "id").is_empty() { service_id() } else { text(payload, "id") },
            "name": text(payload, "name"),
            "category": category,
            "unit": text(payload, "unit"),
            "industry_median": as_sent(&median),
            "industry_top_quartile": as_sent(&top),
            "industry_bottom_quartile": as_sent(&bottom),
            "description": text(payload, "description"),
            "created_at": stamp(payload),
        }),
    )
}

/// `GET /metrics`: the metrics this Book keeps, narrowed by category when asked.
pub fn benchmark_metrics(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let wanted = text(payload, "category");
    let rows = Records::new(graph, METRIC).all_or_page(scope, 500)?;
    Ok(Value::Array(
        rows.into_iter()
            .filter(|row| wanted.is_empty() || text(row, "category") == wanted)
            .collect(),
    ))
}

/// `POST /benchmark`: place a Book's figure against a metric it defined.
pub fn benchmark(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let metric_id = text(payload, "metric_id");
    let held = Records::new(graph, METRIC).get(scope, &metric_id)?;
    let org_value = figure(payload, "organization_value")?;
    let median = figure(&held, "industry_median")?;
    let (percentile, rating) = place(
        &org_value,
        &median,
        &figure(&held, "industry_top_quartile")?,
        &figure(&held, "industry_bottom_quartile")?,
    );
    Records::new(graph, RESULT).create(
        scope,
        &json!({
            "id": if text(payload, "id").is_empty() { service_id() } else { text(payload, "id") },
            "metric_id": metric_id,
            "organization_value": as_sent(&org_value),
            "industry_median": as_sent(&median),
            "percentile_rank": text_figure(&percentile, 2),
            "rating": rating,
            "period": text(payload, "period"),
            "created_at": stamp(payload),
        }),
    )
}

/// `GET /results`: the placements this Book made, newest slice last.
///
/// The shipped service listed, then kept the TRAILING `limit` rows. That is kept rather than corrected: a caller asking
/// for the latest five of a listing that arrives oldest first only gets the latest five this way.
pub fn benchmark_results(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let wanted = text(payload, "metric_id");
    let limit = match payload.get("limit") {
        Some(_) => whole(payload, "limit") as usize,
        None => 50,
    };
    let rows = Records::new(graph, RESULT).all_or_page(scope, 500)?;
    // the store lists newest first: the newest are kept, and answered oldest first
    let mut matching: Vec<Value> = rows
        .into_iter()
        .filter(|row| wanted.is_empty() || text(row, "metric_id") == wanted)
        .take(limit)
        .collect();
    matching.reverse();
    Ok(Value::Array(matching))
}

/// `POST /peer-comparisons`: record another business's figure on a metric.
pub fn add_peer_comparison(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    Records::new(graph, PEER).create(
        scope,
        &json!({
            "id": if text(payload, "id").is_empty() { service_id() } else { text(payload, "id") },
            "metric_id": text(payload, "metric_id"),
            "organization_name": text(payload, "organization_name"),
            "value": as_sent(&figure(payload, "value")?),
            "period": text(payload, "period"),
            "created_at": stamp(payload),
        }),
    )
}

/// `GET /peer-comparisons/{metric_id}`: the peers held for one metric, narrowed by period when asked.
pub fn peer_comparisons(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    metric_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let wanted_period = text(payload, "period");
    let rows = Records::new(graph, PEER).all_or_page(scope, 500)?;
    Ok(Value::Array(
        rows.into_iter()
            .filter(|row| text(row, "metric_id") == metric_id)
            .filter(|row| wanted_period.is_empty() || text(row, "period") == wanted_period)
            .collect(),
    ))
}

/// A label for a figure, so a reading of several metrics can be sorted without re-deriving the band.
pub fn rating_label(percentile: &Money) -> &'static str {
    let at_least = |edge: i64| *percentile >= Money::from_i64(edge);
    if at_least(75) {
        "top_quartile"
    } else if at_least(50) {
        "above_average"
    } else if at_least(25) {
        "average"
    } else {
        "below_average"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;

    fn talked() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    fn metric(graph: &MemoryGraph) -> Value {
        create_metric(
            graph,
            &talked(),
            &json!({"name": "return on assets", "category": "financial", "unit": "percentage",
                    "industry_median": 10.0, "industry_top_quartile": 20.0,
                    "industry_bottom_quartile": 5.0, "now": 1000.0}),
        )
        .expect("a metric")
    }

    #[test]
    fn a_figure_is_placed_in_the_band_it_lands_in() {
        let placed = |org: &str, median: &str, top: &str, bottom: &str| {
            let read = |text: &str| Money::parse(text).expect("a figure");
            let (percentile, rating) = place(&read(org), &read(median), &read(top), &read(bottom));
            (percentile.to_fixed(2), rating)
        };
        let is = |percentile: &str, rating: &'static str| (percentile.to_owned(), rating);
        // the bands are inclusive at their lower edge, so matching the leaders is top quartile
        assert_eq!(placed("20", "10", "20", "5"), is("75.00", "top_quartile"));
        assert_eq!(placed("10", "10", "20", "5"), is("50.00", "above_average"));
        assert_eq!(placed("5", "10", "20", "5"), is("25.00", "average"));
        // the middle of each band is the middle of its span
        assert_eq!(placed("15", "10", "20", "5"), is("62.50", "above_average"));
        assert_eq!(placed("7.5", "10", "20", "5"), is("37.50", "average"));
        // and a metric written as a part of one is read the same way
        assert_eq!(
            placed("0.15", "0.1", "0.2", "0.05"),
            is("62.50", "above_average")
        );
        // far ahead of the industry the percentile runs past a hundred, and is not capped:
        // capping would make the leaders indistinguishable
        assert_eq!(placed("30", "10", "20", "5"), is("87.50", "top_quartile"));
        assert_eq!(placed("60", "10", "20", "5"), is("125.00", "top_quartile"));
        // behind the bottom quartile it falls to nothing and no further
        assert_eq!(placed("4", "10", "20", "5"), is("20.00", "below_average"));
        assert_eq!(placed("0", "10", "20", "5"), is("0.00", "below_average"));
        assert_eq!(placed("-5", "10", "20", "5"), is("0.00", "below_average"));
        // a flat industry has no span to measure by
        assert_eq!(placed("50", "50", "50", "50"), is("75.00", "top_quartile"));
        assert_eq!(placed("5", "0", "0", "0"), is("75.00", "top_quartile"));
        // where less is better, less is ahead
        assert_eq!(placed("30", "45", "30", "60"), is("75.00", "top_quartile"));
        assert_eq!(placed("52.5", "45", "30", "60"), is("37.50", "average"));
    }

    #[test]
    fn a_figure_that_is_missing_or_cannot_be_read_is_refused() {
        let graph = MemoryGraph::new();
        let id = text(&metric(&graph), "id");
        for value in [Value::Null, json!("plenty")] {
            assert!(benchmark(
                &graph,
                &talked(),
                &json!({"metric_id": id, "organization_value": value})
            )
            .is_err());
        }
        // a median outside its own quartiles
        assert!(create_metric(
            &graph,
            &talked(),
            &json!({"name": "x", "category": "growth", "industry_median": 30,
                    "industry_top_quartile": 20, "industry_bottom_quartile": 5})
        )
        .is_err());
    }

    #[test]
    fn a_book_is_benchmarked_against_a_metric_it_defined() {
        let graph = MemoryGraph::new();
        let defined = metric(&graph);
        let id = text(&defined, "id");
        assert_eq!(defined["industry_median"], json!("10.00"));
        assert_eq!(defined["category"], json!("financial"));

        let placed = benchmark(
            &graph,
            &talked(),
            &json!({"metric_id": id, "organization_value": 15.0, "period": "2026-Q1", "now": 2000.0}),
        )
        .expect("a placement");
        assert_eq!(placed["percentile_rank"], json!("62.50"));
        assert_eq!(placed["rating"], json!("above_average"));
        assert_eq!(placed["industry_median"], json!("10.00"));
        assert_eq!(placed["organization_value"], json!("15.00"));
        assert_eq!(placed["period"], json!("2026-Q1"));

        // a metric nobody defined cannot place anything, and another Book's metric is nobody's here
        assert!(benchmark(
            &graph,
            &talked(),
            &json!({"org_value": 1.0, "metric_id": "nope"})
        )
        .is_err());
        let elsewhere = BookScope::new("user-2", "book-2");
        assert!(benchmark(
            &graph,
            &elsewhere,
            &json!({"metric_id": id, "organization_value": 15.0})
        )
        .is_err());
        assert!(
            benchmark_metrics(&graph, &elsewhere, &json!({}))
                .expect("metrics")
                .as_array()
                .map(Vec::len)
                == Some(0)
        );

        // a category nobody agreed on is a bad request, and the listing narrows by the four that stand
        assert!(matches!(
            create_metric(
                &graph,
                &talked(),
                &json!({"name": "x", "category": "sentiment"})
            ),
            Err(StoreError::BadRequest(_))
        ));
        create_metric(
            &graph,
            &talked(),
            &json!({"name": "churn", "category": "customer", "industry_median": 3,
                    "industry_top_quartile": 1, "industry_bottom_quartile": 6}),
        )
        .expect("a metric");
        let financial = benchmark_metrics(&graph, &talked(), &json!({"category": "financial"}))
            .expect("metrics");
        assert_eq!(financial.as_array().map(Vec::len), Some(1));
        let all = benchmark_metrics(&graph, &talked(), &json!({})).expect("metrics");
        assert_eq!(all.as_array().map(Vec::len), Some(2));

        // the results listing keeps the trailing slice, and narrows by metric
        for value in [1.0, 2.0, 3.0] {
            benchmark(
                &graph,
                &talked(),
                &json!({"metric_id": id, "organization_value": value, "period": "2026-Q2"}),
            )
            .expect("a placement");
        }
        let latest = benchmark_results(&graph, &talked(), &json!({"limit": 2})).expect("results");
        let latest = latest.as_array().expect("results");
        assert_eq!(latest.len(), 2);
        assert_eq!(latest[0]["organization_value"], json!("2.00"));
        assert_eq!(latest[1]["organization_value"], json!("3.00"));
        let by_metric =
            benchmark_results(&graph, &talked(), &json!({"metric_id": "other"})).expect("results");
        assert_eq!(by_metric.as_array().map(Vec::len), Some(0));
    }

    #[test]
    fn a_peer_figure_survives_the_metric_it_arrived_before() {
        let graph = MemoryGraph::new();
        // peers are other businesses' numbers, often gathered before the metric was written down here
        let recorded = add_peer_comparison(
            &graph,
            &talked(),
            &json!({"metric_id": "roa", "organization_name": "Moyo Traders", "value": 12.5,
                    "period": "2026-Q1", "now": 1000.0}),
        )
        .expect("a peer");
        assert_eq!(recorded["organization_name"], json!("Moyo Traders"));
        assert_eq!(recorded["value"], json!("12.50"));
        add_peer_comparison(
            &graph,
            &talked(),
            &json!({"metric_id": "roa", "organization_name": "Chuma Ltd", "value": 8.0, "period": "2026-Q2"}),
        )
        .expect("a peer");

        // the metric is only defined now, and the peers collected earlier are still answered
        let defined = metric(&graph);
        assert_eq!(text(&defined, "name"), "return on assets");
        let peers = peer_comparisons(&graph, &talked(), "roa", &json!({})).expect("peers");
        assert_eq!(peers.as_array().map(Vec::len), Some(2));
        let first_quarter =
            peer_comparisons(&graph, &talked(), "roa", &json!({"period": "2026-Q1"}))
                .expect("peers");
        assert_eq!(first_quarter.as_array().map(Vec::len), Some(1));
        let unknown = peer_comparisons(&graph, &talked(), "ebitda", &json!({})).expect("peers");
        assert_eq!(unknown.as_array().map(Vec::len), Some(0));
        // and one Book never reads another's peers
        let elsewhere = BookScope::new("user-2", "book-2");
        assert_eq!(
            peer_comparisons(&graph, &elsewhere, "roa", &json!({}))
                .expect("peers")
                .as_array()
                .map(Vec::len),
            Some(0)
        );
        // a label says what a percentile means, without re-deriving the band
        assert_eq!(rating_label(&Money::from_i64(90)), "top_quartile");
        assert_eq!(rating_label(&Money::from_i64(60)), "above_average");
        assert_eq!(rating_label(&Money::from_i64(30)), "average");
        assert_eq!(rating_label(&Money::from_i64(10)), "below_average");
    }
}
