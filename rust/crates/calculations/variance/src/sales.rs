#![forbid(unsafe_code)]
//! Sales variances, ported from sales-price-variance-service,
//! sales-volume-variance-service and variance-service `/sales-variance`.
//!
//! Two conventions live side by side (both preserved):
//!
//! 1. Revenue-based (sales-price service): per item,
//!    price = (AP - BP) x actual_volume, volume = (AVol - BVol) x BP,
//!    mix = (AVol - revised_budget_volume) x BP, qty = (revised - BVol) x BP
//!    where revised = BVol x (total_actual_volume / total_budget_volume).
//! 2. Contribution-margin-based (sales-volume service): volume variance
//!    on average budgeted CM, mix variance per product, yield = volume - mix.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::figures::read;
use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VarianceItem {
    #[serde(alias = "product_name")]
    pub product: String,
    pub budgeted_price: Money,
    pub actual_price: Money,
    pub budgeted_volume: Money,
    pub actual_volume: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemResult {
    pub product: String,
    #[serde(serialize_with = "two_places")]
    pub sales_price_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub sales_volume_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub sales_mix_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub sales_quantity_variance: Money,
    pub favorable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SalesAnalysisOutput {
    pub company_id: String,
    pub period: String,
    #[serde(serialize_with = "two_places")]
    pub total_sales_price_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_sales_volume_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_sales_mix_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_sales_quantity_variance: Money,
    pub items: Vec<ItemResult>,
}

/// `whole` times `part` over `of`, or nothing when there is nothing to divide by. The division comes last, so that it does
/// not cost a digit.
fn part_of(whole: &Money, part: &Money, of: &Money) -> Money {
    if of.is_zero() {
        return Money::zero();
    }
    whole.times(part).over(of)
}

/// Revenue-based price/volume/mix/quantity analysis (sales-price service).
pub fn sales_price_volume_analysis(
    company_id: &str,
    period: &str,
    items: &[VarianceItem],
) -> SalesAnalysisOutput {
    let total_budget_volume = Money::sum(items.iter().map(|i| &i.budgeted_volume));
    let total_actual_volume = Money::sum(items.iter().map(|i| &i.actual_volume));

    let mut results = Vec::with_capacity(items.len());
    for item in items {
        let price = &item.budgeted_price;
        let price_variance = item.actual_price.minus(price).times(&item.actual_volume);
        let volume_variance = item.actual_volume.minus(&item.budgeted_volume).times(price);
        // what would have been sold of it, had everything sold in the planned mix
        let revised = part_of(
            &total_actual_volume,
            &item.budgeted_volume,
            &total_budget_volume,
        );
        results.push(ItemResult {
            product: item.product.clone(),
            favorable: !price_variance.is_negative() && !volume_variance.is_negative(),
            sales_price_variance: price_variance,
            sales_volume_variance: volume_variance,
            sales_mix_variance: item.actual_volume.minus(&revised).times(price),
            sales_quantity_variance: revised.minus(&item.budgeted_volume).times(price),
        });
    }

    let total = |of: fn(&ItemResult) -> &Money| Money::sum(results.iter().map(of));
    SalesAnalysisOutput {
        company_id: company_id.to_string(),
        period: period.to_string(),
        total_sales_price_variance: total(|item| &item.sales_price_variance),
        total_sales_volume_variance: total(|item| &item.sales_volume_variance),
        total_sales_mix_variance: total(|item| &item.sales_mix_variance),
        total_sales_quantity_variance: total(|item| &item.sales_quantity_variance),
        items: results,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductVolume {
    pub product: String,
    pub budgeted_volume: Money,
    pub actual_volume: Money,
    pub budgeted_price: Money,
    pub budgeted_cost: Money,
}

#[derive(Debug, Clone, Serialize)]
pub struct VolumeCmOutput {
    pub company_id: String,
    pub period: String,
    #[serde(serialize_with = "two_places")]
    pub volume_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub mix_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub yield_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub total_variance: Money,
    pub product_details: Vec<serde_json::Value>,
}

/// CM-based volume/mix/yield analysis (sales-volume service).
pub fn sales_volume_cm_analysis(
    company_id: &str,
    period: &str,
    products: &[ProductVolume],
) -> VolumeCmOutput {
    let total_budget = Money::sum(products.iter().map(|p| &p.budgeted_volume));
    let total_actual = Money::sum(products.iter().map(|p| &p.actual_volume));

    let mut budgeted_cm_total = Money::zero();
    let mut mix_var = Money::zero();
    let mut details = Vec::with_capacity(products.len());
    for p in products {
        let cm = p.budgeted_price.minus(&p.budgeted_cost);
        budgeted_cm_total = budgeted_cm_total.plus(&cm.times(&p.budgeted_volume));
        let expected = part_of(&total_actual, &p.budgeted_volume, &total_budget);
        mix_var = mix_var.plus(&p.actual_volume.minus(&expected).times(&cm));
        let vol_diff = p.actual_volume.minus(&p.budgeted_volume);
        details.push(serde_json::json!({
            "product": p.product,
            "budgeted_volume": p.budgeted_volume,
            "actual_volume": p.actual_volume,
            "volume_diff": vol_diff,
            "contribution_margin": cm.to_every_place(),
            "product_variance": vol_diff.times(&cm).to_fixed(2),
        }));
    }
    let volume_var = part_of(
        &total_actual.minus(&total_budget),
        &budgeted_cm_total,
        &total_budget,
    );

    VolumeCmOutput {
        company_id: company_id.to_string(),
        period: period.to_string(),
        yield_variance: volume_var.minus(&mix_var),
        mix_variance: mix_var,
        total_variance: volume_var.clone(),
        volume_variance: volume_var,
        product_details: details,
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Items {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    items: Vec<VarianceItem>,
}

/// [`sales_price_volume_analysis`] as JSON.
pub fn sales_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Items = read(payload)?;
    let answer = sales_price_volume_analysis(&sent.company_id, &sent.period, &sent.items);
    serde_json::to_value(answer).map_err(|why| why.to_string())
}

#[derive(Debug, Clone, Deserialize)]
struct Volumes {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    period: String,
    products: Vec<ProductVolume>,
}

/// [`sales_volume_cm_analysis`] as JSON.
pub fn contribution_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Volumes = read(payload)?;
    let answer = sales_volume_cm_analysis(&sent.company_id, &sent.period, &sent.products);
    serde_json::to_value(answer).map_err(|why| why.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn price_volume_mix_matches_python_service() {
        let items = vec![VarianceItem {
            product: "widget".into(),
            budgeted_price: m("10"),
            actual_price: m("12"),
            budgeted_volume: m("100"),
            actual_volume: m("90"),
        }];
        let out = sales_price_volume_analysis("c1", "2026-09", &items);
        // price = (12-10)*90 = 180; volume = (90-100)*10 = -100
        // ratio = 0.9; revised = 90; mix = 0; qty = (90-100)*10 = -100
        assert_eq!(out.total_sales_price_variance, m("180"));
        assert_eq!(out.total_sales_volume_variance, m("-100"));
        assert_eq!(out.total_sales_mix_variance, m("0"));
        assert_eq!(out.total_sales_quantity_variance, m("-100"));
        assert!(!out.items[0].favorable); // volume variance -100 < 0
    }

    #[test]
    fn cm_volume_mix_yield_matches_python_service() {
        let products = vec![
            ProductVolume {
                product: "A".into(),
                budgeted_volume: m("100"),
                actual_volume: m("120"),
                budgeted_price: m("10"),
                budgeted_cost: m("6"),
            },
            ProductVolume {
                product: "B".into(),
                budgeted_volume: m("100"),
                actual_volume: m("80"),
                budgeted_price: m("20"),
                budgeted_cost: m("10"),
            },
        ];
        let out = sales_volume_cm_analysis("c1", "2026-09", &products);
        // budget_cm_total = (4*100)+(10*100) = 1400
        // volume = (200-200)*(1400/200) = 0
        // A: expected_at_actual = 200*(100/200)=100; (120-100)*4 = 80
        // B: expected = 100; (80-100)*10 = -200 -> mix = -120
        // yield = 0 - (-120) = 120
        assert_eq!(out.volume_variance, m("0"));
        assert_eq!(out.mix_variance, m("-120"));
        assert_eq!(out.yield_variance, m("120"));
        assert_eq!(out.total_variance, m("0"));
    }

    #[test]
    fn a_long_amount_keeps_its_cent_and_is_answered_as_text() {
        let items = [VarianceItem {
            product: "widget".into(),
            budgeted_price: m("0"),
            actual_price: m("123456789012345678901.55"),
            budgeted_volume: m("3"),
            actual_volume: m("1"),
        }];
        let out = sales_price_volume_analysis("c1", "2026-09", &items);
        let answer = serde_json::to_value(out).expect("an answer");
        assert_eq!(
            answer["total_sales_price_variance"],
            "123456789012345678901.55"
        );
    }
}
