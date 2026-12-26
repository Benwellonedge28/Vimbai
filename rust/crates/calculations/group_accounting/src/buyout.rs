//! A partner leaving: what is owed, and how the difference is shared out.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::consolidation::{share_of, shown};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemainingPartner {
    pub partner_id: String,
    pub name: String,
    pub share_pct: Money,
}

impl RemainingPartner {
    pub fn new(partner_id: &str, name: &str, share_pct: Money) -> RemainingPartner {
        RemainingPartner {
            partner_id: partner_id.to_string(),
            name: name.to_string(),
            share_pct,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuyoutRequest {
    pub company_id: String,
    pub outgoing_partner_id: String,
    pub outgoing_partner_name: String,
    pub capital_balance: Money,
    pub share_of_goodwill: Money,
    pub share_of_reserves: Money,
    pub loan_to_partner: Money,
    pub agreed_payment: Money,
    pub remaining_partners: Vec<RemainingPartner>,
}

impl BuyoutRequest {
    pub fn new(
        company_id: &str,
        partner_id: &str,
        partner_name: &str,
        capital_balance: Money,
        agreed_payment: Money,
    ) -> BuyoutRequest {
        BuyoutRequest {
            company_id: company_id.to_string(),
            outgoing_partner_id: partner_id.to_string(),
            outgoing_partner_name: partner_name.to_string(),
            capital_balance,
            share_of_goodwill: Money::zero(),
            share_of_reserves: Money::zero(),
            loan_to_partner: Money::zero(),
            agreed_payment,
            remaining_partners: Vec::new(),
        }
    }

    pub fn owing(mut self, goodwill: Money, reserves: Money, loan: Money) -> BuyoutRequest {
        self.share_of_goodwill = goodwill;
        self.share_of_reserves = reserves;
        self.loan_to_partner = loan;
        self
    }

    pub fn with_remaining(mut self, partners: Vec<RemainingPartner>) -> BuyoutRequest {
        self.remaining_partners = partners;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BuyoutResult {
    pub company_id: String,
    pub outgoing_partner: String,
    #[serde(serialize_with = "two_places")]
    pub capital_due: Money,
    #[serde(serialize_with = "two_places")]
    pub goodwill_due: Money,
    #[serde(serialize_with = "two_places")]
    pub reserves_due: Money,
    #[serde(serialize_with = "two_places")]
    pub loan_due: Money,
    #[serde(serialize_with = "two_places")]
    pub total_payable: Money,
    #[serde(serialize_with = "two_places")]
    pub agreed_payment: Money,
    #[serde(serialize_with = "two_places")]
    pub difference: Money,
    #[serde(serialize_with = "two_places")]
    pub gain_or_loss_on_retirement: Money,
    pub remaining_partner_adjustments: Vec<Value>,
}

/// Settle a retiring partner.
///
/// Preserved quirk: `difference` is payable-minus-agreed and `gain_or_loss` is
/// its negation, so a payment *above* the dues reports a positive gain to the
/// outgoing partner. Both fields are kept with their original signs because
/// posted journals already reference them; read `difference` as the amount the
/// remaining partners absorb.
pub fn settle(request: &BuyoutRequest) -> BuyoutResult {
    let total_payable = Money::sum([
        &request.capital_balance,
        &request.share_of_goodwill,
        &request.share_of_reserves,
        &request.loan_to_partner,
    ]);
    let difference = total_payable.minus(&request.agreed_payment);

    // shared out so that the parts add up to the difference, to the cent; nobody has a part when nobody has a share
    let weights: Vec<Money> = request
        .remaining_partners
        .iter()
        .map(|partner| partner.share_pct.clone())
        .collect();
    let parts = if Money::sum(&weights).is_zero() {
        vec![Money::zero(); weights.len()]
    } else {
        difference.allocate(&weights, 2)
    };
    let adjustments = request
        .remaining_partners
        .iter()
        .zip(&parts)
        .map(|(partner, part)| {
            json!({
                "partner_id": partner.partner_id,
                "name": partner.name,
                "capital_adjustment": shown(part),
                "share_pct": partner.share_pct,
            })
        })
        .collect();

    BuyoutResult {
        company_id: request.company_id.clone(),
        outgoing_partner: request.outgoing_partner_name.clone(),
        capital_due: request.capital_balance.clone(),
        goodwill_due: request.share_of_goodwill.clone(),
        reserves_due: request.share_of_reserves.clone(),
        loan_due: request.loan_to_partner.clone(),
        total_payable,
        agreed_payment: request.agreed_payment.clone(),
        gain_or_loss_on_retirement: difference.negate(),
        difference,
        remaining_partner_adjustments: adjustments,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GoodwillRequest {
    pub company_id: String,
    pub partners: Vec<RemainingPartner>,
    pub capitals: Vec<Money>,
    pub avg_profit: Money,
    /// How many years of the extra profit are paid for. Part of a year counts.
    pub years: Money,
    pub rate: Money,
}

impl GoodwillRequest {
    pub fn new(company_id: &str, avg_profit: Money) -> GoodwillRequest {
        GoodwillRequest {
            company_id: company_id.to_string(),
            partners: Vec::new(),
            capitals: Vec::new(),
            avg_profit,
            years: Money::zero(),
            rate: Money::zero(),
        }
    }

    pub fn with_capital(
        mut self,
        partner_id: &str,
        name: &str,
        share_pct: Money,
        capital: Money,
    ) -> GoodwillRequest {
        self.partners
            .push(RemainingPartner::new(partner_id, name, share_pct));
        self.capitals.push(capital);
        self
    }

    pub fn over_years(mut self, years: Money) -> GoodwillRequest {
        self.years = years;
        self
    }

    pub fn at_rate(mut self, rate: Money) -> GoodwillRequest {
        self.rate = rate;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GoodwillResult {
    pub company_id: String,
    #[serde(serialize_with = "two_places")]
    pub total_goodwill: Money,
    #[serde(serialize_with = "two_places")]
    pub super_profit: Money,
    pub normal_return_rate: Money,
    pub partner_goodwill_shares: IndexMap<String, Value>,
}

/// Super-profit goodwill: profit above a normal return on capital, capitalised.
pub fn goodwill(request: &GoodwillRequest) -> GoodwillResult {
    let normal_profit = Money::sum(&request.capitals).times(&request.rate);
    let super_profit = request.avg_profit.minus(&normal_profit);
    let total = super_profit.times(&request.years);

    let shares: IndexMap<String, Value> = request
        .partners
        .iter()
        .map(|partner| {
            let share = share_of(&total, &partner.share_pct);
            (partner.partner_id.clone(), shown(&share))
        })
        .collect();

    GoodwillResult {
        company_id: request.company_id.clone(),
        total_goodwill: total,
        super_profit,
        normal_return_rate: request.rate.clone(),
        partner_goodwill_shares: shares,
    }
}
