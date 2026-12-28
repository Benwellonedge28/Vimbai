//! How a company does against its targets for the environment, its people and the way it is run.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{percent, read, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Metric {
    #[serde(default)]
    name: String,
    value: Money,
    #[serde(default)]
    unit: String,
    #[serde(default)]
    target: Option<Money>,
    /// Is less better? Without it, it is for the environment and not for the other two.
    #[serde(default)]
    lower_is_better: Option<bool>,
}

impl Metric {
    fn is_met(&self, lower: bool) -> Option<bool> {
        let target = self.target.as_ref()?;
        Some(if self.lower_is_better.unwrap_or(lower) {
            self.value <= *target
        } else {
            self.value >= *target
        })
    }
}

/// What the agencies that rate companies said, as the caller has it.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Ratings {
    msci_rating: Option<String>,
    cdp_score: Option<String>,
    sustainalytics_risk: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: Value,
    #[serde(default)]
    reporting_period: Value,
    #[serde(default)]
    framework: Value,
    #[serde(default)]
    environmental_metrics: Vec<Metric>,
    #[serde(default)]
    social_metrics: Vec<Metric>,
    #[serde(default)]
    governance_metrics: Vec<Metric>,
    #[serde(default)]
    agency_ratings: Ratings,
}

/// The report. The score is the part of the targets that were met, each target counting the same. A figure without a target is
/// shown with `no_target` and is not in the score.
///
/// Until 2026-12-26 every company had the same ratings of three agencies, a figure without a target had met it, and more
/// accidents than the target were on track.
pub fn report_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let (mut met, mut counted) = (0, 0);
    let mut gaps = Vec::new();
    let mut shape = |metrics: &[Metric], kind: &str, lower: bool, words: [&str; 2], gap: &str| {
        let lines = metrics.iter().map(|metric| {
            let status = match metric.is_met(lower) {
                None => "no_target",
                Some(good) => {
                    counted += 1;
                    if good {
                        met += 1;
                        words[0]
                    } else {
                        gaps.push(format!("{kind}: {} {gap}", metric.name));
                        words[1]
                    }
                }
            };
            json!({
                "metric_name": metric.name,
                "category": kind,
                "value": metric.value,
                "unit": metric.unit,
                "target": metric.target,
                "status": status,
            })
        });
        lines.collect::<Vec<Value>>()
    };
    let track = ["on_track", "below_target"];
    let missed = "target not met";
    let environment = shape(
        &request.environmental_metrics,
        "Environmental",
        true,
        track,
        missed,
    );
    let social = shape(&request.social_metrics, "Social", false, track, missed);
    let rules = ["compliant", "non_compliant"];
    let governance = shape(
        &request.governance_metrics,
        "Governance",
        false,
        rules,
        "below threshold",
    );

    let score = percent(&Money::from_i64(met), &Money::from_i64(counted));
    let recommendations = if counted == 0 {
        json!(["Set a target for each figure, so that progress can be measured"])
    } else if gaps.is_empty() {
        json!(["Continue stakeholder engagement", "Enhance ESG disclosures"])
    } else {
        json!([
            "Address identified gaps in next reporting period",
            "Set ambitious but achievable targets",
            "Improve data collection processes",
        ])
    };
    if gaps.is_empty() {
        let none = if counted == 0 {
            "No targets were set"
        } else {
            "All ESG targets on track"
        };
        gaps.push(none.to_string());
    }
    Ok(json!({
        "company_id": request.company_id,
        "reporting_period": request.reporting_period,
        "framework": request.framework,
        "environmental_metrics": environment,
        "social_metrics": social,
        "governance_metrics": governance,
        "overall_esg_score": text_or_null(score.as_ref(), 2),
        "rating_agency_comparison": {
            "msci_rating": request.agency_ratings.msci_rating,
            "cdp_score": request.agency_ratings.cdp_score,
            "sustainalytics_risk": request.agency_ratings.sustainalytics_risk,
        },
        "gaps_identified": gaps,
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked() -> Value {
        json!({
            "company_id": "c-1", "reporting_period": "FY2026", "framework": "GRI",
            "environmental_metrics": [
                { "name": "Carbon intensity", "value": 120, "unit": "tCO2e/m", "target": 100 },
                { "name": "Water use", "value": 900, "unit": "ML", "target": 1000 },
                { "name": "Waste", "value": 7 },
            ],
            "social_metrics": [
                { "name": "Safety incidents", "value": 2, "target": 1, "lower_is_better": true },
                { "name": "Training hours", "value": 40, "target": 30 },
            ],
            "governance_metrics": [
                { "name": "Board independence", "value": "0.55", "target": "0.5" },
                { "name": "Ethics training", "value": "0.8", "target": "0.95" },
            ],
        })
    }

    #[test]
    fn each_figure_is_judged_in_its_own_direction() {
        let out = report_from_json(&asked()).unwrap();
        assert_eq!(out["environmental_metrics"][0]["status"], "below_target");
        assert_eq!(out["environmental_metrics"][1]["status"], "on_track");
        assert_eq!(out["social_metrics"][0]["status"], "below_target");
        assert_eq!(out["social_metrics"][1]["status"], "on_track");
        assert_eq!(out["governance_metrics"][0]["status"], "compliant");
        assert_eq!(out["governance_metrics"][1]["status"], "non_compliant");
        assert_eq!(
            out["gaps_identified"][2],
            "Governance: Ethics training below threshold"
        );
    }

    #[test]
    fn the_score_counts_only_figures_with_a_target() {
        let out = report_from_json(&asked()).unwrap();
        assert_eq!(out["environmental_metrics"][2]["status"], "no_target");
        // three of six
        assert_eq!(out["overall_esg_score"], "50.00");
        let none = json!({ "environmental_metrics": [{ "name": "Emissions", "value": 999 }] });
        let none = report_from_json(&none).unwrap();
        assert!(none["overall_esg_score"].is_null());
        assert_eq!(none["gaps_identified"], json!(["No targets were set"]));
    }

    #[test]
    fn no_agency_rated_a_company_that_did_not_say_so() {
        let mut asked = asked();
        let ratings = &report_from_json(&asked).unwrap()["rating_agency_comparison"];
        assert!(ratings["msci_rating"].is_null() && ratings["cdp_score"].is_null());
        asked["agency_ratings"] = json!({ "msci_rating": "BB" });
        let ratings = &report_from_json(&asked).unwrap()["rating_agency_comparison"];
        assert_eq!(ratings["msci_rating"], "BB");
    }

    #[test]
    fn without_gaps_the_advice_is_to_go_on() {
        let good = json!({ "social_metrics": [{ "name": "Training", "value": 10, "target": 5 }] });
        let out = report_from_json(&good).unwrap();
        assert_eq!(out["gaps_identified"], json!(["All ESG targets on track"]));
        assert_eq!(out["recommendations"][0], "Continue stakeholder engagement");
        assert_eq!(out["overall_esg_score"], "100.00");
    }

    #[test]
    fn a_figure_that_was_not_measured_is_refused() {
        let asked = json!({ "environmental_metrics": [{ "name": "Emissions", "target": 5 }] });
        assert!(report_from_json(&asked).unwrap_err().contains("value"));
    }
}
