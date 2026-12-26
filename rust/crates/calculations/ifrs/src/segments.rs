//! IFRS 8: which parts of a business have to be reported on their own, and how they add up to the whole.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{percent, read, text, text_or_null};
use vimbai_common::Money;

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
struct Segment {
    #[serde(default)]
    segment_id: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default, alias = "type")]
    segment_type: String,
    revenue: Money,
    /// The part of the revenue that comes from other segments.
    #[serde(default)]
    intersegment_revenue: Money,
    expenses: Money,
    profit_or_loss: Money,
    assets: Money,
    #[serde(default)]
    liabilities: Money,
    /// Whether it has figures of its own. Without them it cannot be reported.
    #[serde(default = "yes")]
    identifiable: bool,
}

/// A segment is reported from a tenth of the revenue, of the assets, or of the profits or the losses, whichever of the two
/// add up to more. Together those reported need three quarters of the revenue from customers.
///
/// Until 2026-12-26 a profit was compared with what was left after the losses, so one large loss made every segment
/// reportable, and profits that cancelled out made none.
pub fn report_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        company_id: String,
        fiscal_year: i64,
        segments: Vec<Segment>,
        #[serde(default)]
        reconciliation_revenue: Money,
        #[serde(default)]
        reconciliation_expenses: Money,
    }
    let request: Request = read(payload)?;
    let segments = &request.segments;
    let revenue = Money::sum(segments.iter().map(|one| &one.revenue));
    let expenses = Money::sum(segments.iter().map(|one| &one.expenses));
    let profit = Money::sum(segments.iter().map(|one| &one.profit_or_loss));
    let assets = Money::sum(segments.iter().map(|one| &one.assets));
    let zero = Money::zero();
    let of = |losses: bool| {
        let some = segments.iter().map(|one| &one.profit_or_loss);
        Money::sum(some.filter(|one| one.is_negative() == losses)).abs()
    };
    let (profits, losses) = (of(false), of(true));
    let results = if profits > losses { profits } else { losses };

    let tenth = Money::from_i64(10);
    let reaches = |part: &Money, whole: &Money| percent(part, whole) >= Some(tenth.clone());
    let from_customers = |one: &Segment| one.revenue.minus(&one.intersegment_revenue);
    let (mut count, mut covered, mut customers) = (0, zero.clone(), zero);
    let mut detail = Vec::new();
    for (index, one) in segments.iter().enumerate() {
        let reportable = one.identifiable
            && (reaches(&one.revenue, &revenue)
                || reaches(&one.profit_or_loss.abs(), &results)
                || reaches(&one.assets, &assets));
        customers = customers.plus(&from_customers(one));
        if reportable {
            count += 1;
            covered = covered.plus(&from_customers(one));
        }
        let place = || format!("segment-{}", index + 1);
        detail.push(json!({
            "segment_id": one.segment_id.clone().unwrap_or_else(place),
            "name": one.name,
            "type": one.segment_type,
            "revenue": text(&one.revenue, 2),
            "expenses": text(&one.expenses, 2),
            "profit_or_loss": text(&one.profit_or_loss, 2),
            "assets": text(&one.assets, 2),
            "liabilities": text(&one.liabilities, 2),
            "revenue_pct": text_or_null(percent(&one.revenue, &revenue).as_ref(), 1),
            "is_reportable": reportable,
        }));
    }
    let covered = percent(&covered, &customers);
    let enough = covered.as_ref().map(|part| *part >= Money::from_i64(75));
    Ok(json!({
        "company_id": request.company_id,
        "fiscal_year": request.fiscal_year,
        "reportable_segments": count,
        "total_revenue": text(&revenue, 2),
        "total_profit": text(&profit, 2),
        "total_assets": text(&assets, 2),
        "segments": detail,
        "customer_revenue_covered": text_or_null(covered.as_ref(), 1),
        "covers_three_quarters": enough,
        "reconciliation": {
            "segments_revenue": text(&revenue, 2),
            "consolidated_revenue": text(&revenue.plus(&request.reconciliation_revenue), 2),
            "reconciliation_difference": text(&request.reconciliation_revenue, 2),
            "segments_expenses": text(&expenses, 2),
            "consolidated_expenses": text(&expenses.plus(&request.reconciliation_expenses), 2),
        },
        "disclosure_notes": [
            format!("{count} reportable segments identified under IFRS 8"),
            "Segment identification based on internal management reporting",
            "Geographic and business segment information disclosed separately",
            "Inter-segment transactions eliminated in reconciliation",
        ],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(name: &str, revenue: &str, profit: &str, assets: &str) -> Value {
        json!({"name": name, "segment_type": "business", "revenue": revenue, "expenses": "1",
               "profit_or_loss": profit, "assets": assets})
    }

    fn report(segments: Vec<Value>) -> Value {
        report_from_json(
            &json!({"company_id": "c-1", "fiscal_year": 2026, "segments": segments,
            "reconciliation_revenue": "-50", "reconciliation_expenses": "3"}),
        )
        .unwrap()
    }

    fn reported(out: &Value) -> Vec<bool> {
        let all = out["segments"].as_array().unwrap();
        all.iter()
            .map(|one| one["is_reportable"].as_bool().unwrap())
            .collect()
    }

    #[test]
    fn a_tenth_of_anything_is_enough() {
        let out = report(vec![
            segment("Large", "9000", "910", "9000"),
            segment("Revenue", "1000", "0", "0"),
            segment("Assets", "0", "0", "1000"),
            segment("Small", "0", "90", "0"),
        ]);
        assert_eq!(reported(&out), [true, true, true, false]);
        assert_eq!(out["reportable_segments"], 3);
        assert_eq!(out["segments"][1]["revenue_pct"], "10.0");
        assert_eq!(out["segments"][1]["segment_id"], "segment-2");
    }

    #[test]
    fn a_profit_is_compared_with_the_profits_or_the_losses() {
        // the profits are 1000 and the losses 990, so 90 is not a tenth, though only 10 are left
        let out = report(vec![
            segment("Good", "5000", "910", "5000"),
            segment("Bad", "5000", "-990", "5000"),
            segment("Small", "0", "90", "0"),
        ]);
        assert_eq!(reported(&out), [true, true, false]);
        assert_eq!(out["total_profit"], "10.00");
    }

    #[test]
    fn those_reported_need_three_quarters_of_the_customers() {
        let mut inside = segment("Inside", "600", "10", "600");
        inside["intersegment_revenue"] = json!("500");
        let mut unnamed = segment("Mixed", "400", "10", "400");
        unnamed["identifiable"] = json!(false);
        let out = report(vec![inside, unnamed]);
        assert_eq!(reported(&out), [true, false]);
        assert_eq!(out["customer_revenue_covered"], "20.0");
        assert_eq!(out["covers_three_quarters"], false);
    }

    #[test]
    fn the_segments_add_up_to_the_whole() {
        let out = report(vec![segment("A", "123456789012345678901.55", "1", "1")]);
        let whole = &out["reconciliation"];
        assert_eq!(whole["segments_revenue"], "123456789012345678901.55");
        assert_eq!(whole["consolidated_revenue"], "123456789012345678851.55");
        assert_eq!(whole["consolidated_expenses"], "4.00");
        assert_eq!(report(vec![])["covers_three_quarters"], Value::Null);
    }

    #[test]
    fn a_figure_that_is_not_there_is_refused() {
        let segments = json!([{"name": "A", "revenue": "1", "expenses": "1", "assets": "1"}]);
        let asked = json!({"company_id": "c-1", "fiscal_year": 2026, "segments": segments});
        let error = report_from_json(&asked).unwrap_err();
        assert!(error.contains("profit_or_loss"), "{error}");
    }
}
