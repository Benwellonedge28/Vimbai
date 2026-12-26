//! group-tax-service `/consolidate`: group consolidation with loss
//! offsetting and the service's savings formula.

use serde::{Deserialize, Serialize};
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::hundredths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubsidiaryTax {
    pub entity_id: String,
    pub entity_name: String,
    pub pre_tax_income: Money,
    pub tax_paid: Money,
    pub tax_rate: Money,
    #[serde(default)]
    pub loss_carryforward: Money,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupTaxRequest {
    pub group_id: String,
    pub fiscal_year: i64,
    pub subsidiaries: Vec<SubsidiaryTax>,
    #[serde(default = "default_group_rate")]
    pub group_tax_rate: Money,
    #[serde(default)]
    pub intercompany_eliminations: Money,
}

fn default_group_rate() -> Money {
    hundredths(25)
}

#[derive(Debug, Clone, Serialize)]
pub struct SubsidiarySummary {
    pub entity_id: String,
    pub name: String,
    #[serde(serialize_with = "two_places")]
    pub pre_tax_income: Money,
    #[serde(serialize_with = "two_places")]
    pub tax_paid: Money,
    pub rate: Money,
    #[serde(serialize_with = "two_places")]
    pub loss_carryforward: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct GroupTaxResult {
    pub group_id: String,
    pub fiscal_year: i64,
    #[serde(serialize_with = "two_places")]
    pub consolidated_income: Money,
    #[serde(serialize_with = "two_places")]
    pub consolidated_tax: Money,
    #[serde(serialize_with = "two_places")]
    pub total_tax_already_paid: Money,
    #[serde(serialize_with = "two_places")]
    pub net_group_tax: Money,
    #[serde(serialize_with = "two_places")]
    pub tax_savings_from_consolidation: Money,
    pub subsidiary_summary: Vec<SubsidiarySummary>,
}

pub fn consolidate_group_tax(req: &GroupTaxRequest) -> GroupTaxResult {
    let all = &req.subsidiaries;
    let total_income = Money::sum(all.iter().map(|s| &s.pre_tax_income));
    let total_tax_paid = Money::sum(all.iter().map(|s| &s.tax_paid));

    let consolidated_income = total_income
        .minus(&req.intercompany_eliminations)
        .max_zero();
    let consolidated_tax = consolidated_income.times(&req.group_tax_rate);

    let mut standalone_tax = Money::zero();
    let mut overpaid = Money::zero();
    for s in all {
        let alone = s.pre_tax_income.max_zero().times(&s.tax_rate);
        if !s.pre_tax_income.max_zero().is_zero() {
            overpaid = overpaid.plus(&alone.minus(&s.tax_paid));
        }
        standalone_tax = standalone_tax.plus(&alone);
    }

    // Faithful to the service: savings = standalone - consolidated - overpaid,
    // floored at zero (the formula double-counts by design in the original).
    let savings = standalone_tax
        .minus(&consolidated_tax)
        .minus(&overpaid)
        .max_zero();

    let summary = req
        .subsidiaries
        .iter()
        .map(|s| SubsidiarySummary {
            entity_id: s.entity_id.clone(),
            name: s.entity_name.clone(),
            pre_tax_income: s.pre_tax_income.clone(),
            tax_paid: s.tax_paid.clone(),
            rate: s.tax_rate.clone(),
            loss_carryforward: s.loss_carryforward.clone(),
        })
        .collect();

    GroupTaxResult {
        group_id: req.group_id.clone(),
        fiscal_year: req.fiscal_year,
        consolidated_income: consolidated_income.round(2),
        net_group_tax: consolidated_tax.minus(&total_tax_paid).max_zero().round(2),
        consolidated_tax: consolidated_tax.round(2),
        total_tax_already_paid: total_tax_paid.round(2),
        tax_savings_from_consolidation: savings.round(2),
        subsidiary_summary: summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn req() -> GroupTaxRequest {
        GroupTaxRequest {
            group_id: "g1".into(),
            fiscal_year: 2026,
            group_tax_rate: m("0.25"),
            intercompany_eliminations: m("10000"),
            subsidiaries: vec![
                SubsidiaryTax {
                    entity_id: "e1".into(),
                    entity_name: "Alpha".into(),
                    pre_tax_income: m("200000"),
                    tax_paid: m("50000"),
                    tax_rate: m("0.25"),
                    loss_carryforward: m("0"),
                },
                SubsidiaryTax {
                    entity_id: "e2".into(),
                    entity_name: "Beta".into(),
                    pre_tax_income: m("-50000"),
                    tax_paid: m("0"),
                    tax_rate: m("0.30"),
                    loss_carryforward: m("50000"),
                },
            ],
        }
    }

    #[test]
    fn consolidation_offsets_losses() {
        let r = consolidate_group_tax(&req());
        // total income 200k - 50k - 10k elim = 140k; consolidated tax 35k
        assert_eq!(r.consolidated_income, m("140000"));
        assert_eq!(r.consolidated_tax, m("35000"));
        assert_eq!(r.total_tax_already_paid, m("50000"));
        // net group tax floored at zero since prepaid exceeds liability
        assert_eq!(r.net_group_tax, m("0"));
        assert_eq!(r.subsidiary_summary.len(), 2);
        assert_eq!(r.subsidiary_summary[1].loss_carryforward, m("50000"));
    }

    #[test]
    fn savings_never_negative() {
        let r = consolidate_group_tax(&req());
        assert!(r.tax_savings_from_consolidation >= m("0"));
    }

    #[test]
    fn all_losses_means_zero_consolidated_income() {
        let mut q = req();
        q.subsidiaries[0].pre_tax_income = m("-100000");
        let r = consolidate_group_tax(&q);
        assert_eq!(r.consolidated_income, m("0"));
        assert_eq!(r.consolidated_tax, m("0"));
    }
}
