//! tax-risk-service `/assess`: exposure weighting and risk bands.

use serde::{Deserialize, Serialize};
use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl RiskLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            RiskLevel::Low => "low",
            RiskLevel::Medium => "medium",
            RiskLevel::High => "high",
            RiskLevel::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxRisk {
    pub risk_id: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub risk_type: String,
    pub potential_exposure: Money,
    pub probability: Money,
    #[serde(default)]
    pub jurisdiction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxRiskRequest {
    pub company_id: String,
    pub risks: Vec<TaxRisk>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RiskDetail {
    pub risk_id: String,
    pub description: String,
    pub risk_type: String,
    #[serde(serialize_with = "two_places")]
    pub potential_exposure: Money,
    pub probability: Money,
    #[serde(serialize_with = "two_places")]
    pub weighted_score: Money,
    pub level: String,
    pub jurisdiction: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaxRiskAssessment {
    pub company_id: String,
    pub overall_risk_level: String,
    #[serde(serialize_with = "two_places")]
    pub total_exposure: Money,
    #[serde(serialize_with = "two_places")]
    pub weighted_exposure: Money,
    pub risk_count: usize,
    pub risks: Vec<RiskDetail>,
    pub recommendations: Vec<String>,
}

pub fn assess_tax_risk(req: &TaxRiskRequest) -> TaxRiskAssessment {
    let score = |r: &TaxRisk| r.potential_exposure.times(&r.probability);
    let level = |score: &Money, critical: i64, high: i64, medium: i64| {
        if *score > Money::from_i64(critical) {
            RiskLevel::Critical
        } else if *score > Money::from_i64(high) {
            RiskLevel::High
        } else if *score > Money::from_i64(medium) {
            RiskLevel::Medium
        } else {
            RiskLevel::Low
        }
    };
    let total_exposure = Money::sum(req.risks.iter().map(|r| &r.potential_exposure));
    let scores: Vec<Money> = req.risks.iter().map(score).collect();
    let weighted = Money::sum(&scores);
    let overall = level(&weighted, 500_000, 100_000, 25_000);

    let details = req
        .risks
        .iter()
        .zip(&scores)
        .map(|(r, score)| RiskDetail {
            risk_id: r.risk_id.clone(),
            description: r.description.clone(),
            risk_type: r.risk_type.clone(),
            potential_exposure: r.potential_exposure.clone(),
            probability: r.probability.clone(),
            weighted_score: score.round(2),
            level: level(score, 250_000, 50_000, 10_000).as_str().to_string(),
            jurisdiction: r.jurisdiction.clone(),
        })
        .collect();

    let recommendations = vec![
        "Conduct regular transfer pricing documentation reviews".to_string(),
        "Implement real-time VAT reconciliation to minimize VAT gaps".to_string(),
        "Monitor permanent establishment risks in cross-border operations".to_string(),
        "Maintain up-to-date tax treaty position documentation".to_string(),
        "Engage external tax advisors for high-exposure areas".to_string(),
    ];

    TaxRiskAssessment {
        company_id: req.company_id.clone(),
        overall_risk_level: overall.as_str().to_string(),
        total_exposure: total_exposure.round(2),
        weighted_exposure: weighted.round(2),
        risk_count: req.risks.len(),
        risks: details,
        recommendations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn risk(id: &str, exposure: Money, probability: Money) -> TaxRisk {
        TaxRisk {
            risk_id: id.into(),
            description: format!("risk {id}"),
            risk_type: "vat".into(),
            potential_exposure: exposure,
            probability,
            jurisdiction: "ZW".into(),
        }
    }

    #[test]
    fn overall_bands() {
        let low = assess_tax_risk(&TaxRiskRequest {
            company_id: "c".into(),
            risks: vec![risk("r1", m("100000"), m("0.1"))],
        });
        assert_eq!(low.weighted_exposure, m("10000"));
        assert_eq!(low.overall_risk_level, "low");

        let med = assess_tax_risk(&TaxRiskRequest {
            company_id: "c".into(),
            risks: vec![risk("r1", m("200000"), m("0.2"))],
        });
        assert_eq!(med.overall_risk_level, "medium");

        let high = assess_tax_risk(&TaxRiskRequest {
            company_id: "c".into(),
            risks: vec![risk("r1", m("1000000"), m("0.15"))],
        });
        assert_eq!(high.overall_risk_level, "high");

        let crit = assess_tax_risk(&TaxRiskRequest {
            company_id: "c".into(),
            risks: vec![risk("r1", m("1000000"), m("0.6"))],
        });
        assert_eq!(crit.overall_risk_level, "critical");
    }

    #[test]
    fn per_risk_levels_and_totals() {
        let r = assess_tax_risk(&TaxRiskRequest {
            company_id: "c".into(),
            risks: vec![
                risk("r1", m("600000"), m("0.5")),
                risk("r2", m("50000"), m("0.3")),
            ],
        });
        assert_eq!(r.risk_count, 2);
        assert_eq!(r.total_exposure, m("650000"));
        assert_eq!(r.weighted_exposure, m("315000"));
        assert_eq!(r.risks[0].level, "critical"); // 300_000 > 250_000
        assert_eq!(r.risks[1].level, "medium"); // 15_000 in (10_000, 50_000]
    }

    #[test]
    fn empty_risk_set_is_low() {
        let r = assess_tax_risk(&TaxRiskRequest {
            company_id: "c".into(),
            risks: vec![],
        });
        assert_eq!(r.overall_risk_level, "low");
        assert_eq!(r.weighted_exposure, m("0"));
        assert_eq!(r.recommendations.len(), 5);
    }
}
