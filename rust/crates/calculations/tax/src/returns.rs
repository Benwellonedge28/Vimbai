//! tax-return-preparation-service `/prepare`: 25% flat corporate rate
//! with permanent adjustments and credits.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::hundredths;

#[derive(Debug, Clone, Serialize)]
pub struct TaxComponent {
    pub component_name: String,
    #[serde(serialize_with = "two_places")]
    pub taxable_amount: Money,
    pub tax_rate: Money,
    #[serde(serialize_with = "two_places")]
    pub tax_amount: Money,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxReturnRequest {
    pub company_id: String,
    pub fiscal_year: i64,
    pub accounting_profit: Money,
    #[serde(default)]
    pub permanent_differences: Vec<BTreeMap<String, Money>>,
    #[serde(default)]
    pub temporary_differences: Vec<BTreeMap<String, Money>>,
    #[serde(default)]
    pub tax_credits: Vec<BTreeMap<String, Money>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaxReturnResult {
    pub company_id: String,
    pub fiscal_year: i64,
    pub tax_components: Vec<TaxComponent>,
    #[serde(serialize_with = "two_places")]
    pub total_taxable_income: Money,
    #[serde(serialize_with = "two_places")]
    pub total_tax_payable: Money,
    pub effective_tax_rate: Money,
    #[serde(serialize_with = "two_places")]
    pub deferred_tax_assets: Money,
    #[serde(serialize_with = "two_places")]
    pub deferred_tax_liabilities: Money,
}

/// `deferred_tax_assets` sums the odd "dtl_assets" key and
/// `deferred_tax_liabilities` sums "dtl_liabilities", exactly as the
/// service does (the key names are inherited from its data shape).
pub fn prepare_tax_return(req: &TaxReturnRequest) -> TaxReturnResult {
    let added = |rows: &[BTreeMap<String, Money>], key: &str| {
        Money::sum(rows.iter().filter_map(|row| row.get(key)))
    };
    let taxable_income = req
        .accounting_profit
        .plus(&added(&req.permanent_differences, "adjustment"));
    let dta = added(&req.temporary_differences, "dtl_assets");
    let dtl = added(&req.temporary_differences, "dtl_liabilities");

    let tax_rate = hundredths(25);
    let total_tax = taxable_income.times(&tax_rate);
    let credits = added(&req.tax_credits, "credit_amount");
    let net_tax = total_tax.minus(&credits).max_zero();

    TaxReturnResult {
        company_id: req.company_id.clone(),
        fiscal_year: req.fiscal_year,
        tax_components: vec![
            TaxComponent {
                component_name: "Corporate Income Tax".into(),
                taxable_amount: taxable_income.clone(),
                tax_rate,
                tax_amount: total_tax,
            },
            TaxComponent {
                component_name: "Tax Credits".into(),
                taxable_amount: Money::zero(),
                tax_rate: Money::zero(),
                tax_amount: credits.negate(),
            },
        ],
        total_taxable_income: taxable_income.round(2),
        effective_tax_rate: net_tax.over(&req.accounting_profit).round(4),
        total_tax_payable: net_tax.round(2),
        deferred_tax_assets: dta.round(2),
        deferred_tax_liabilities: dtl.round(2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn req() -> TaxReturnRequest {
        let mut perm = BTreeMap::new();
        perm.insert("adjustment".to_string(), m("30000"));
        let mut td_a = BTreeMap::new();
        td_a.insert("dtl_assets".to_string(), m("12000"));
        let mut td_l = BTreeMap::new();
        td_l.insert("dtl_liabilities".to_string(), m("25000"));
        let mut credit = BTreeMap::new();
        credit.insert("credit_amount".to_string(), m("40000"));
        TaxReturnRequest {
            company_id: "c1".into(),
            fiscal_year: 2026,
            accounting_profit: m("400000"),
            permanent_differences: vec![perm],
            temporary_differences: vec![td_a, td_l],
            tax_credits: vec![credit],
        }
    }

    #[test]
    fn taxable_income_and_payable() {
        let r = prepare_tax_return(&req());
        // 400_000 + 30_000 = 430_000 * 0.25 = 107_500 - 40_000 credits = 67_500
        assert_eq!(r.total_taxable_income, m("430000"));
        assert_eq!(r.total_tax_payable, m("67500"));
        assert_eq!(r.effective_tax_rate, m("0.1688"));
        assert_eq!(r.tax_components[1].tax_amount, m("-40000"));
    }

    #[test]
    fn deferred_balances_from_odd_keys() {
        let r = prepare_tax_return(&req());
        assert_eq!(r.deferred_tax_assets, m("12000"));
        assert_eq!(r.deferred_tax_liabilities, m("25000"));
    }

    #[test]
    fn credits_cannot_push_below_zero() {
        let mut q = req();
        q.tax_credits = vec![BTreeMap::from([("credit_amount".to_string(), m("500000"))])];
        q.permanent_differences = vec![];
        let r = prepare_tax_return(&q);
        assert_eq!(r.total_tax_payable, m("0"));
    }
}
