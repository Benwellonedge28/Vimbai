//! Business combination: what the acquirer paid against what it got.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::consolidation::shown;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IdentifiableAsset {
    pub name: String,
    pub fair_value: Money,
    /// `tangible`, `intangible`, `liability`.
    pub r#type: String,
}

impl IdentifiableAsset {
    pub fn new(name: &str, fair_value: Money, kind: &str) -> IdentifiableAsset {
        IdentifiableAsset {
            name: name.to_string(),
            fair_value,
            r#type: kind.to_string(),
        }
    }

    pub fn tangible(name: &str, fair_value: Money) -> IdentifiableAsset {
        IdentifiableAsset::new(name, fair_value, "tangible")
    }

    pub fn intangible(name: &str, fair_value: Money) -> IdentifiableAsset {
        IdentifiableAsset::new(name, fair_value, "intangible")
    }

    pub fn liability(name: &str, fair_value: Money) -> IdentifiableAsset {
        IdentifiableAsset::new(name, fair_value, "liability")
    }

    fn is_liability(&self) -> bool {
        self.r#type == "liability"
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AcquisitionRequest {
    pub company_id: String,
    pub acquirer: String,
    pub acquiree: String,
    pub purchase_price: Money,
    pub goodwill_recognized: bool,
    pub identifiable_assets: Vec<IdentifiableAsset>,
    pub contingent_consideration: Money,
    pub acquisition_costs: Money,
    pub non_controlling_interest: Money,
}

impl AcquisitionRequest {
    pub fn new(
        company_id: &str,
        acquirer: &str,
        acquiree: &str,
        purchase_price: Money,
    ) -> AcquisitionRequest {
        AcquisitionRequest {
            company_id: company_id.to_string(),
            acquirer: acquirer.to_string(),
            acquiree: acquiree.to_string(),
            purchase_price,
            goodwill_recognized: true,
            identifiable_assets: Vec::new(),
            contingent_consideration: Money::zero(),
            acquisition_costs: Money::zero(),
            non_controlling_interest: Money::zero(),
        }
    }

    pub fn with_assets(mut self, assets: Vec<IdentifiableAsset>) -> AcquisitionRequest {
        self.identifiable_assets = assets;
        self
    }

    pub fn with_consideration(mut self, contingent: Money, nci: Money) -> AcquisitionRequest {
        self.contingent_consideration = contingent;
        self.non_controlling_interest = nci;
        self
    }

    /// Acquisition costs are expensed under IFRS 3, so they are recorded and
    /// deliberately kept out of the consideration.
    pub fn with_costs(mut self, costs: Money) -> AcquisitionRequest {
        self.acquisition_costs = costs;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AcquisitionResult {
    pub company_id: String,
    pub acquirer: String,
    pub acquiree: String,
    #[serde(serialize_with = "two_places")]
    pub purchase_price: Money,
    #[serde(serialize_with = "two_places")]
    pub total_identifiable_assets: Money,
    #[serde(serialize_with = "two_places")]
    pub total_identifiable_liabilities: Money,
    #[serde(serialize_with = "two_places")]
    pub net_identifiable_assets: Money,
    #[serde(serialize_with = "two_places")]
    pub goodwill: Money,
    #[serde(serialize_with = "two_places")]
    pub bargain_purchase: Money,
    #[serde(serialize_with = "two_places")]
    pub contingent_consideration: Money,
    #[serde(serialize_with = "two_places")]
    pub acquisition_costs: Money,
    #[serde(serialize_with = "two_places")]
    pub non_controlling_interest: Money,
    pub goodwill_recognized: bool,
    /// The service's wire name for the same list.
    pub purchase_price_allocation: Vec<Value>,
}

/// What part of all the assets this one is, in per cent. Assets below one count as one, so that nothing divides by zero.
pub(crate) fn allocation_pct(value: &Money, total_assets: &Money) -> String {
    let one = Money::from_i64(1);
    let of = if *total_assets > one {
        total_assets
    } else {
        &one
    };
    let part = value.abs().times(&Money::from_i64(100)).over(of);
    part.to_fixed(1)
}

/// Allocate the consideration.
///
/// Preserved quirk: `goodwill` is reported whenever the consideration exceeds
/// net assets, even when the caller said not to recognise it; the flag only
/// controls whether the goodwill line appears in the allocation.
pub fn acquire(request: &AcquisitionRequest) -> AcquisitionResult {
    let mut total_assets = Money::zero();
    let mut total_liabilities = Money::zero();
    for asset in &request.identifiable_assets {
        if asset.is_liability() {
            total_liabilities = total_liabilities.plus(&asset.fair_value.abs());
        } else {
            total_assets = total_assets.plus(&asset.fair_value);
        }
    }
    let net_identifiable = total_assets.minus(&total_liabilities);

    let consideration = Money::sum([
        &request.purchase_price,
        &request.contingent_consideration,
        &request.non_controlling_interest,
    ]);
    let goodwill = consideration.minus(&net_identifiable);
    let bargain = goodwill.negate().max_zero();

    let mut allocation: Vec<Value> = request
        .identifiable_assets
        .iter()
        .map(|asset| {
            json!({
                "asset": asset.name,
                "type": asset.r#type,
                "fair_value": shown(&asset.fair_value),
                "allocation_pct": allocation_pct(&asset.fair_value, &total_assets),
            })
        })
        .collect();

    if goodwill > Money::zero() && request.goodwill_recognized {
        allocation.push(json!({
            "asset": "Goodwill",
            "type": "intangible",
            "fair_value": shown(&goodwill),
            "allocation_pct": "0.0",
        }));
    }
    if bargain > Money::zero() {
        allocation.push(json!({
            "asset": "Bargain Purchase Gain",
            "type": "income",
            "fair_value": shown(&bargain),
            "allocation_pct": "0.0",
        }));
    }

    AcquisitionResult {
        company_id: request.company_id.clone(),
        acquirer: request.acquirer.clone(),
        acquiree: request.acquiree.clone(),
        purchase_price: request.purchase_price.clone(),
        total_identifiable_assets: total_assets,
        total_identifiable_liabilities: total_liabilities,
        net_identifiable_assets: net_identifiable,
        goodwill,
        bargain_purchase: bargain,
        contingent_consideration: request.contingent_consideration.clone(),
        acquisition_costs: request.acquisition_costs.clone(),
        non_controlling_interest: request.non_controlling_interest.clone(),
        goodwill_recognized: request.goodwill_recognized,
        purchase_price_allocation: allocation,
    }
}
