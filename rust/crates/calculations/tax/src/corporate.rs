//! tax-calculation-service: progressive brackets, VAT, withholding,
//! plus tax-provision-service's deferred-tax provision.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::hundredths;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaxType {
    Corporate,
    Vat,
    Withholding,
    CapitalGains,
    Paye,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxBracket {
    pub min_amount: Money,
    pub max_amount: Option<Money>,
    pub rate: Money,
}

/// Zimbabwe corporate brackets (2026 fixture from the Python service).
pub fn default_zw_brackets() -> Vec<TaxBracket> {
    let bracket = |from: i64, to: Option<i64>, rate: i64| TaxBracket {
        min_amount: Money::from_i64(from),
        max_amount: to.map(Money::from_i64),
        rate: hundredths(rate),
    };
    vec![
        bracket(0, Some(12_500), 0),
        bracket(12_500, Some(25_000), 20),
        bracket(25_000, Some(75_000), 25),
        bracket(75_000, None, 35),
    ]
}

/// The tax, the part of it from each bracket, and the rate of the last bracket reached. A part is named
/// `bracket_<from>_<rate>`.
pub fn calculate_progressive_tax(
    amount: &Money,
    brackets: &[TaxBracket],
) -> (Money, BTreeMap<String, Money>, Money) {
    let mut tax_owed = Money::zero();
    let mut breakdown = BTreeMap::new();
    let mut marginal_rate = Money::zero();
    let mut remaining = amount.max_zero();

    for b in brackets {
        let room = b.max_amount.as_ref().map(|to| to.minus(&b.min_amount));
        let here = match room {
            Some(room) if room < remaining => room,
            _ => remaining.clone(),
        };
        if here.is_zero() || here.is_negative() {
            continue;
        }
        let tax = here.times(&b.rate);
        tax_owed = tax_owed.plus(&tax);
        let (from, rate) = (b.min_amount.to_every_place(), b.rate.to_every_place());
        breakdown.insert(format!("bracket_{from}_{rate}"), tax);
        marginal_rate = b.rate.clone();
        remaining = remaining.minus(&here);
    }
    (tax_owed, breakdown, marginal_rate)
}

#[derive(Debug, Clone, Serialize)]
pub struct TaxCalculation {
    pub company_id: String,
    pub tax_type: TaxType,
    #[serde(serialize_with = "two_places")]
    pub taxable_amount: Money,
    #[serde(serialize_with = "two_places")]
    pub deductions: Money,
    #[serde(serialize_with = "two_places")]
    pub tax_owed: Money,
    pub effective_rate: Money,
    pub marginal_rate: Money,
    pub breakdown: BTreeMap<String, Money>,
    pub fiscal_year: i64,
}

#[allow(clippy::too_many_arguments)]
/// `country` only matters for withholding (ZW 10%, else 15%).
pub fn calculate_tax(
    company_id: &str,
    tax_type: TaxType,
    country: &str,
    taxable_amount: &Money,
    deductions: &Money,
    brackets: Option<&[TaxBracket]>,
    fiscal_year: i64,
) -> TaxCalculation {
    let net_taxable = taxable_amount.minus(deductions).max_zero();
    let flat = |name: &str, rate: Money| {
        let owed = net_taxable.times(&rate);
        let breakdown = BTreeMap::from([(name.to_string(), owed.clone())]);
        (owed, rate.clone(), rate, breakdown)
    };

    let (tax_owed, effective_rate, marginal_rate, breakdown) = match tax_type {
        TaxType::Vat => flat("vat_standard", hundredths(15)),
        TaxType::Withholding => {
            let rate = if country == "ZW" { 10 } else { 15 };
            flat("withholding", hundredths(rate))
        }
        _ => {
            let usual = default_zw_brackets();
            let brackets = brackets.unwrap_or(&usual);
            let (owed, breakdown, marginal) = calculate_progressive_tax(&net_taxable, brackets);
            let effective = owed.over(&taxable_amount.max_zero()).round(4);
            (owed, effective, marginal, breakdown)
        }
    };

    TaxCalculation {
        company_id: company_id.to_string(),
        tax_type,
        taxable_amount: taxable_amount.clone(),
        deductions: deductions.clone(),
        tax_owed: tax_owed.round(2),
        effective_rate,
        marginal_rate,
        breakdown,
        fiscal_year,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TempDifferenceType {
    Taxable,
    Deductible,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TempDifference {
    pub book_amount: Money,
    pub tax_amount: Money,
    #[serde(rename = "type")]
    pub kind: TempDifferenceType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxProvisionRequest {
    pub company_id: String,
    pub fiscal_year: i64,
    pub pre_tax_income: Money,
    #[serde(default)]
    pub permanent_differences: Money,
    #[serde(default)]
    pub temp_differences: Vec<TempDifference>,
    #[serde(default)]
    pub loss_carryforward: Money,
    pub statutory_rate: Money,
    #[serde(default)]
    pub valuation_allowance: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaxProvisionResult {
    pub company_id: String,
    pub fiscal_year: i64,
    #[serde(serialize_with = "two_places")]
    pub current_tax_expense: Money,
    #[serde(serialize_with = "two_places")]
    pub deferred_tax_expense: Money,
    #[serde(serialize_with = "two_places")]
    pub total_tax_expense: Money,
    pub effective_rate: Money,
    #[serde(serialize_with = "two_places")]
    pub deferred_tax_assets: Money,
    #[serde(serialize_with = "two_places")]
    pub deferred_tax_liabilities: Money,
    #[serde(serialize_with = "two_places")]
    pub net_deferred_tax: Money,
    #[serde(serialize_with = "two_places")]
    pub valuation_allowance: Money,
    #[serde(serialize_with = "two_places")]
    pub loss_carryforward_utilized: Money,
    pub statutory_rate: Money,
}

/// tax-provision-service `/calculate` (deferred tax / IAS 12 shape).
pub fn tax_provision(req: &TaxProvisionRequest) -> TaxProvisionResult {
    let mut taxable_income = req.pre_tax_income.plus(&req.permanent_differences);
    let mut dta = Money::zero();
    let mut dtl = Money::zero();
    for td in &req.temp_differences {
        let diff = td.book_amount.minus(&td.tax_amount);
        let deferred = diff.abs().times(&req.statutory_rate);
        match td.kind {
            TempDifferenceType::Taxable => {
                taxable_income = taxable_income.plus(&diff);
                dtl = dtl.plus(&deferred);
            }
            TempDifferenceType::Deductible => {
                taxable_income = taxable_income.minus(&diff);
                dta = dta.plus(&deferred);
            }
        }
    }

    // a loss of earlier years is used as far as there is income
    let income = taxable_income.max_zero();
    let loss = req.loss_carryforward.max_zero();
    let utilized = if loss < income { loss } else { income.clone() };
    let current_tax = income.minus(&utilized).times(&req.statutory_rate);

    let deferred_tax = dtl.minus(&dta);
    let total_tax = current_tax.plus(&deferred_tax);
    TaxProvisionResult {
        company_id: req.company_id.clone(),
        fiscal_year: req.fiscal_year,
        effective_rate: total_tax.over(&req.pre_tax_income).round(4),
        current_tax_expense: current_tax.round(2),
        net_deferred_tax: deferred_tax
            .negate()
            .minus(&req.valuation_allowance)
            .round(2),
        deferred_tax_expense: deferred_tax.round(2),
        total_tax_expense: total_tax.round(2),
        deferred_tax_assets: dta.round(2),
        deferred_tax_liabilities: dtl.round(2),
        valuation_allowance: req.valuation_allowance.clone(),
        loss_carryforward_utilized: utilized.round(2),
        statutory_rate: req.statutory_rate.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn progressive_zw_brackets() {
        // 100_000 taxable: 12_500 free, 12_500*0.20=2_500,
        // 50_000*0.25=12_500, 25_000*0.35=8_750 -> 23_750
        let (owed, bd, marginal) = calculate_progressive_tax(&m("100000"), &default_zw_brackets());
        assert_eq!(owed, m("23750"));
        assert_eq!(marginal, m("0.35"));
        assert_eq!(bd.len(), 4);
        assert_eq!(bd["bracket_75000.00_0.35"], m("8750"));
    }

    #[test]
    fn progressive_mid_bracket() {
        let (owed, _bd, marginal) = calculate_progressive_tax(&m("20000"), &default_zw_brackets());
        assert_eq!(owed, m("1500")); // 7_500 * m("0.20")
        assert_eq!(marginal, m("0.20"));
    }

    #[test]
    fn zero_income_stays_zero() {
        let (owed, bd, marginal) = calculate_progressive_tax(&m("0"), &default_zw_brackets());
        assert_eq!(owed, m("0"));
        assert!(bd.is_empty());
        assert_eq!(marginal, m("0"));
    }

    #[test]
    fn vat_flat_15() {
        let r = calculate_tax("c1", TaxType::Vat, "ZW", &m("10000"), &m("0"), None, 2026);
        assert_eq!(r.tax_owed, m("1500"));
        assert_eq!(r.effective_rate, m("0.15"));
        assert_eq!(r.breakdown["vat_standard"], m("1500"));
    }

    #[test]
    fn withholding_country_rates() {
        let zw = calculate_tax(
            "c1",
            TaxType::Withholding,
            "ZW",
            &m("10000"),
            &m("0"),
            None,
            2026,
        );
        assert_eq!(zw.tax_owed, m("1000"));
        let other = calculate_tax(
            "c1",
            TaxType::Withholding,
            "ZA",
            &m("10000"),
            &m("0"),
            None,
            2026,
        );
        assert_eq!(other.tax_owed, m("1500"));
    }

    #[test]
    fn corporate_deductions_floor_at_zero() {
        let r = calculate_tax(
            "c1",
            TaxType::Corporate,
            "ZW",
            &m("5000"),
            &m("9000"),
            None,
            2026,
        );
        assert_eq!(r.tax_owed, m("0"));
        assert_eq!(r.effective_rate, m("0"));
    }

    #[test]
    fn a_part_is_named_after_its_bracket() {
        let (_, bd, _) = calculate_progressive_tax(&m("30000"), &default_zw_brackets());
        assert!(
            bd.contains_key("bracket_0.00_0.00"),
            "keys: {:?}",
            bd.keys().collect::<Vec<_>>()
        );
        assert!(bd.contains_key("bracket_12500.00_0.20"));
    }

    fn provision_req() -> TaxProvisionRequest {
        TaxProvisionRequest {
            company_id: "c1".into(),
            fiscal_year: 2026,
            pre_tax_income: m("500000"),
            permanent_differences: m("20000"),
            temp_differences: vec![
                TempDifference {
                    book_amount: m("150000"),
                    tax_amount: m("100000"),
                    kind: TempDifferenceType::Taxable,
                },
                TempDifference {
                    book_amount: m("80000"),
                    tax_amount: m("100000"),
                    kind: TempDifferenceType::Deductible,
                },
            ],
            loss_carryforward: m("0"),
            statutory_rate: m("0.25"),
            valuation_allowance: m("0"),
        }
    }

    #[test]
    fn provision_deferred_tax() {
        let r = tax_provision(&provision_req());
        // Python: 520_000 +50_000, then -= (80_000-100_000) -> 590_000
        // (the deductible branch subtracts a negative diff, i.e. adds)
        assert_eq!(r.current_tax_expense, m("147500"));
        // dtl 50_000*0.25=12_500, dta 20_000*0.25=5_000, deferred = 7_500
        assert_eq!(r.deferred_tax_assets, m("5000"));
        assert_eq!(r.deferred_tax_liabilities, m("12500"));
        assert_eq!(r.deferred_tax_expense, m("7500"));
        assert_eq!(r.total_tax_expense, m("155000"));
        assert_eq!(r.effective_rate, m("0.31"));
        // net = dta - dtl - allowance = 5_000 - 12_500
        assert_eq!(r.net_deferred_tax, m("-7500"));
    }

    #[test]
    fn provision_loss_carryforward() {
        let mut req = provision_req();
        req.pre_tax_income = m("100000");
        req.permanent_differences = m("0");
        req.temp_differences = vec![];
        req.loss_carryforward = m("40000");
        let r = tax_provision(&req);
        assert_eq!(r.loss_carryforward_utilized, m("40000"));
        // 100_000 - 40_000 = 60_000 * 0.25 = 15_000
        assert_eq!(r.current_tax_expense, m("15000"));
    }

    #[test]
    fn provision_valuation_allowance_reduces_net_deferred() {
        let mut req = provision_req();
        req.valuation_allowance = m("3000");
        let r = tax_provision(&req);
        assert_eq!(r.net_deferred_tax, m("-10500"));
        assert_eq!(
            r.total_tax_expense,
            m("155000"),
            "allowance does not hit P&L tax here"
        );
    }
}
