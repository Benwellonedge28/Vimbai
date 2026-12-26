//! Partnership profit allocation: salaries, interest on capital, then the residual.

use serde::{Deserialize, Serialize};

use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::consolidation::share_of;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Partner {
    pub partner_id: String,
    pub name: String,
    pub capital_contribution: Money,
    pub profit_share_pct: Money,
    pub salary: Money,
    /// The yearly rate the partners agreed for this partner. None is made up.
    pub interest_on_capital_rate: Money,
    pub drawings: Money,
}

impl Partner {
    pub fn new(
        partner_id: &str,
        name: &str,
        capital_contribution: Money,
        profit_share_pct: Money,
    ) -> Partner {
        Partner {
            partner_id: partner_id.to_string(),
            name: name.to_string(),
            capital_contribution,
            profit_share_pct,
            salary: Money::zero(),
            interest_on_capital_rate: Money::zero(),
            drawings: Money::zero(),
        }
    }

    pub fn with_salary(mut self, salary: Money) -> Partner {
        self.salary = salary;
        self
    }

    pub fn with_drawings(mut self, drawings: Money) -> Partner {
        self.drawings = drawings;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PartnershipRequest {
    pub company_id: String,
    pub period: String,
    pub partners: Vec<Partner>,
    pub net_profit: Money,
}

impl PartnershipRequest {
    pub fn new(
        company_id: &str,
        period: &str,
        partners: Vec<Partner>,
        net_profit: Money,
    ) -> PartnershipRequest {
        PartnershipRequest {
            company_id: company_id.to_string(),
            period: period.to_string(),
            partners,
            net_profit,
        }
    }

    /// One rate of interest on capital for every partner.
    pub fn at_rate(mut self, rate: Money) -> PartnershipRequest {
        for partner in &mut self.partners {
            partner.interest_on_capital_rate = rate.clone();
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PartnerAccount {
    pub partner_id: String,
    pub name: String,
    #[serde(serialize_with = "two_places")]
    pub opening_capital: Money,
    #[serde(serialize_with = "two_places")]
    pub salary: Money,
    #[serde(serialize_with = "two_places")]
    pub interest_on_capital: Money,
    #[serde(serialize_with = "two_places")]
    pub profit_share: Money,
    #[serde(serialize_with = "two_places")]
    pub drawings: Money,
    #[serde(serialize_with = "two_places")]
    pub closing_capital: Money,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PartnershipResult {
    pub company_id: String,
    pub period: String,
    #[serde(serialize_with = "two_places")]
    pub total_salary: Money,
    #[serde(serialize_with = "two_places")]
    pub total_interest: Money,
    #[serde(serialize_with = "two_places")]
    pub total_profit_share: Money,
    #[serde(serialize_with = "two_places")]
    pub residual_profit: Money,
    /// What salaries and interest went over the profit by. No partner has been charged it.
    #[serde(serialize_with = "two_places")]
    pub loss_not_shared: Money,
    pub partner_accounts: Vec<PartnerAccount>,
}

/// Allocate a period's profit.
///
/// Preserved quirks: a residual loss is floored at zero, so the partners are
/// never allocated a negative share and the drawings still leave capital above
/// what the accounts would show in reality; and when the shares sum to zero the
/// split is made equal rather than refused. Both are load-bearing for existing
/// partner statements, so they stay, labelled, and `loss_not_shared` shows what was left out.
///
/// Every amount is rounded to the cent before it is added, and shares of 100% together are split so that they add up to the
/// residual. A statement therefore adds up from its own lines.
pub fn allocate(request: &PartnershipRequest) -> PartnershipResult {
    let partners = &request.partners;
    let interest: Vec<Money> = partners
        .iter()
        .map(|partner| {
            let rate = &partner.interest_on_capital_rate;
            partner.capital_contribution.times(rate).round(2)
        })
        .collect();
    let total_salary = Money::sum(partners.iter().map(|partner| &partner.salary));
    let total_interest = Money::sum(&interest);
    let left = request
        .net_profit
        .minus(&total_salary)
        .minus(&total_interest)
        .round(2);
    let residual = left.clone().max_zero();

    let weights: Vec<Money> = partners
        .iter()
        .map(|partner| partner.profit_share_pct.clone())
        .collect();
    let stated = Money::sum(&weights);
    let whole = stated == Money::from_i64(100) && !weights.iter().any(Money::is_negative);
    let shares = if stated.is_zero() || whole {
        residual.allocate(&weights, 2)
    } else {
        // shares that do not make a whole are taken as they are, so part of the profit stays unallocated
        let part = |weight| share_of(&residual, weight).round(2);
        weights.iter().map(part).collect()
    };
    let total_profit_share = Money::sum(&shares);

    let accounts = partners
        .iter()
        .zip(interest)
        .zip(shares)
        .map(|((partner, interest), profit_share)| PartnerAccount {
            partner_id: partner.partner_id.clone(),
            name: partner.name.clone(),
            opening_capital: partner.capital_contribution.clone(),
            salary: partner.salary.clone(),
            closing_capital: partner
                .capital_contribution
                .plus(&partner.salary)
                .plus(&interest)
                .plus(&profit_share)
                .minus(&partner.drawings),
            interest_on_capital: interest,
            profit_share,
            drawings: partner.drawings.clone(),
        })
        .collect();

    PartnershipResult {
        company_id: request.company_id.clone(),
        period: request.period.clone(),
        total_salary,
        total_interest,
        total_profit_share,
        residual_profit: residual,
        loss_not_shared: left.negate().max_zero(),
        partner_accounts: accounts,
    }
}
