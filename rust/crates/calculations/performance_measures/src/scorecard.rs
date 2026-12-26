//! Balanced scorecard: four perspectives, weighted achievement, and the actions
//! a shortfall should trigger.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{json, Value};

use vimbai_common::Money;

/// A score, which is a percentage and not an amount.
fn one_place<S: Serializer>(score: &Money, out: S) -> Result<S::Ok, S::Error> {
    out.serialize_str(&score.to_fixed(1))
}

/// The four perspectives, in the order the service emitted them.
pub const PERSPECTIVES: [&str; 4] = ["financial", "customer", "internal", "learning_growth"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kpi {
    pub name: String,
    /// One of [`PERSPECTIVES`]; anything else lands in financial.
    pub perspective: String,
    pub target: Money,
    pub actual: Money,
    pub weight: Money,
    pub unit: String,
}

impl Kpi {
    pub fn new(name: &str, perspective: &str, target: Money, actual: Money) -> Kpi {
        Kpi {
            name: name.to_string(),
            perspective: perspective.to_string(),
            target,
            actual,
            weight: Money::from_i64(1),
            unit: "number".to_string(),
        }
    }

    pub fn weighted(mut self, weight: Money) -> Kpi {
        self.weight = weight;
        self
    }

    /// Achievement, capped at 100%: beating a target earns no extra credit and
    /// a zero or negative target is treated as already met.
    pub fn achievement(&self) -> Money {
        let met = Money::from_i64(100);
        if self.target > Money::zero() && self.actual < self.target {
            self.actual.times(&met).over(&self.target)
        } else {
            met
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScorecardRequest {
    pub company_id: String,
    pub period: String,
    pub kpis: Vec<Kpi>,
}

impl ScorecardRequest {
    pub fn new(company_id: &str, period: &str, kpis: Vec<Kpi>) -> ScorecardRequest {
        ScorecardRequest {
            company_id: company_id.to_string(),
            period: period.to_string(),
            kpis,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScorecardResult {
    pub company_id: String,
    pub period: String,
    #[serde(serialize_with = "one_place")]
    pub financial_score: Money,
    #[serde(serialize_with = "one_place")]
    pub customer_score: Money,
    #[serde(serialize_with = "one_place")]
    pub internal_score: Money,
    #[serde(serialize_with = "one_place")]
    pub learning_score: Money,
    #[serde(serialize_with = "one_place")]
    pub overall_score: Money,
    pub perspectives: IndexMap<String, Value>,
    pub action_items: Vec<String>,
}

/// Score the period.
///
/// An area's score is how far its targets were met, by weight, in per cent. The overall score is the plain mean of the
/// areas that have targets, so twelve financial targets count as much as one for learning. An area without targets has a
/// score of 0 and does not count. Until 2026-12-26 every score was 100 times too large.
pub fn score(request: &ScorecardRequest) -> ScorecardResult {
    let mut buckets: IndexMap<String, (Vec<Value>, Money, Money)> = IndexMap::new();
    for perspective in PERSPECTIVES {
        buckets.insert(
            perspective.to_string(),
            (Vec::new(), Money::zero(), Money::zero()),
        );
    }
    let mut action_items: Vec<String> = Vec::new();

    for kpi in &request.kpis {
        let key = if buckets.contains_key(&kpi.perspective) {
            kpi.perspective.clone()
        } else {
            "financial".to_string()
        };
        let achievement = kpi.achievement();
        let entry = buckets.get_mut(&key).expect("bucket exists");
        entry.0.push(json!({
            "name": kpi.name,
            "target": kpi.target,
            "actual": kpi.actual,
            "achievement_pct": achievement.to_fixed(1),
            "weight": kpi.weight,
        }));
        entry.1 = entry.1.plus(&achievement.times(&kpi.weight));
        entry.2 = entry.2.plus(&kpi.weight);
        if achievement < Money::from_i64(80) {
            action_items.push(format!(
                "{}: Below target ({}%) - review strategy",
                kpi.name,
                achievement.to_fixed(0)
            ));
        }
    }

    let mut perspectives: IndexMap<String, Value> = IndexMap::new();
    let mut scores: IndexMap<String, Money> = IndexMap::new();
    let mut scored = Vec::new();
    for perspective in PERSPECTIVES {
        let (kpis, weighted, weight_total) = buckets.get(perspective).cloned().unwrap_or_default();
        let score = if weight_total.is_zero() {
            Money::zero()
        } else {
            scored.push(perspective);
            weighted.over(&weight_total).round(1)
        };
        perspectives.insert(
            perspective.to_string(),
            json!({ "kpis": kpis, "score": score.to_fixed(1) }),
        );
        scores.insert(perspective.to_string(), score);
    }

    let areas = Money::from_i64(scored.len().max(1) as i64);
    let overall = Money::sum(scores.values()).over(&areas).round(1);
    if scored.is_empty() {
        action_items.push("No targets to score".to_string());
    } else if overall < Money::from_i64(70) {
        action_items.insert(
            0,
            "Overall performance below 70% - strategic realignment needed".to_string(),
        );
    } else if overall >= Money::from_i64(90) {
        action_items.insert(
            0,
            "Excellent performance across all perspectives".to_string(),
        );
    }
    if action_items.is_empty() {
        action_items.push("All KPIs on track".to_string());
    }

    ScorecardResult {
        company_id: request.company_id.clone(),
        period: request.period.clone(),
        financial_score: scores["financial"].clone(),
        customer_score: scores["customer"].clone(),
        internal_score: scores["internal"].clone(),
        learning_score: scores["learning_growth"].clone(),
        overall_score: overall,
        perspectives,
        action_items,
    }
}
