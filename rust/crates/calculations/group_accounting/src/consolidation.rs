//! Consolidation: a parent and the companies it owns, less what they traded with each other.
//!
//! Every figure comes from the caller. A figure nobody sent is not guessed: the totals that need it are `null`, and
//! `missing_figures` names the company and the figure. Groups of lines that no company sent at all (the cash flow, the
//! split into long and short term) are left out.
//!
//! Two methods are kept as they were, because changing them moves reported figures and is a decision for the owner:
//! revenue and profit of a subsidiary count in proportion to ownership while its assets and liabilities count in full,
//! and the outside owners' share is the plain average of their percentages, taken of the added-up profit and equity.

use std::collections::BTreeMap;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{json, Map, Value};

use vimbai_common::Money;

/// The named figures of one company. A name that is not there was not given, which is not the same as zero.
pub type Figures = BTreeMap<String, Money>;

/// An amount as it is answered: two decimal places, as text, so that no digit is lost.
pub(crate) fn shown(amount: &Money) -> Value {
    json!(amount.round(2).to_fixed(2))
}

/// A result's amount on its way out, the same way.
pub(crate) fn two_places<S: Serializer>(amount: &Money, out: S) -> Result<S::Ok, S::Error> {
    out.serialize_str(&amount.round(2).to_fixed(2))
}

/// An amount that may not be known.
pub(crate) fn shown_or_null(amount: Option<&Money>) -> Value {
    amount.map_or(Value::Null, shown)
}

/// What a percentage is of an amount.
pub(crate) fn share_of(amount: &Money, percentage: &Money) -> Money {
    amount.times(percentage).over(&Money::from_i64(100))
}

/// Refuses a share of a company that is below nothing or above all of it.
pub(crate) fn check_percentage(name: &str, percentage: &Money) -> Result<(), String> {
    if percentage.is_negative() || *percentage > Money::from_i64(100) {
        return Err(format!("{name} must be between 0 and 100"));
    }
    Ok(())
}

/// A figure that a total needs and that was not sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MissingFigure {
    pub company: String,
    pub figure: String,
}

fn main_figures(revenue: Money, profit: Money, assets: Money, liabilities: Money) -> Figures {
    [
        ("revenue", revenue),
        ("profit", profit),
        ("assets", assets),
        ("liabilities", liabilities),
    ]
    .into_iter()
    .map(|(name, amount)| (name.to_string(), amount))
    .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubsidiaryFinancials {
    pub subsidiary_id: String,
    pub name: String,
    /// Percentage owned by the group, 0-100.
    pub ownership_percentage: Money,
    pub non_controlling_interests_percentage: Money,
    pub goodwill: Money,
    /// What the outside owners' part is worth, when it was valued.
    pub nci_fair_value: Option<Money>,
    pub figures: Figures,
}

impl SubsidiaryFinancials {
    pub fn new(
        subsidiary_id: &str,
        name: &str,
        ownership_percentage: Money,
        revenue: Money,
        profit: Money,
        assets: Money,
        liabilities: Money,
    ) -> SubsidiaryFinancials {
        SubsidiaryFinancials {
            subsidiary_id: subsidiary_id.to_string(),
            name: name.to_string(),
            non_controlling_interests_percentage: Money::from_i64(100).minus(&ownership_percentage),
            ownership_percentage,
            goodwill: Money::zero(),
            nci_fair_value: None,
            figures: main_figures(revenue, profit, assets, liabilities),
        }
    }

    pub fn with_equity(mut self, equity: Money) -> SubsidiaryFinancials {
        self.figures.insert("equity".to_string(), equity);
        self
    }

    pub fn with_goodwill(mut self, goodwill: Money) -> SubsidiaryFinancials {
        self.goodwill = goodwill;
        self
    }

    /// The equity stated, or else what is left of the assets after the liabilities.
    fn equity(&self) -> Option<Money> {
        self.figures.get("equity").cloned().or_else(|| {
            let assets = self.figures.get("assets")?;
            Some(assets.minus(self.figures.get("liabilities")?))
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IntercompanyTransaction {
    pub description: String,
    /// `sale` or `dividend`.
    pub transaction_type: String,
    pub amount: Money,
}

impl IntercompanyTransaction {
    pub fn sale(description: &str, amount: Money) -> IntercompanyTransaction {
        IntercompanyTransaction {
            description: description.to_string(),
            transaction_type: "sale".to_string(),
            amount,
        }
    }

    pub fn dividend(description: &str, amount: Money) -> IntercompanyTransaction {
        IntercompanyTransaction {
            description: description.to_string(),
            transaction_type: "dividend".to_string(),
            amount,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParentFinancials {
    pub figures: Figures,
}

impl ParentFinancials {
    pub fn new(
        revenue: Money,
        profit: Money,
        assets: Money,
        liabilities: Money,
    ) -> ParentFinancials {
        ParentFinancials {
            figures: main_figures(revenue, profit, assets, liabilities),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConsolidationRequest {
    pub parent_company_id: String,
    pub period: String,
    pub parent: ParentFinancials,
    pub subsidiaries: Vec<SubsidiaryFinancials>,
    pub intercompany_transactions: Vec<IntercompanyTransaction>,
}

impl ConsolidationRequest {
    pub fn new(
        parent_company_id: &str,
        period: &str,
        parent: ParentFinancials,
    ) -> ConsolidationRequest {
        ConsolidationRequest {
            parent_company_id: parent_company_id.to_string(),
            period: period.to_string(),
            parent,
            subsidiaries: Vec::new(),
            intercompany_transactions: Vec::new(),
        }
    }

    pub fn with_subsidiaries(
        mut self,
        subsidiaries: Vec<SubsidiaryFinancials>,
    ) -> ConsolidationRequest {
        self.subsidiaries = subsidiaries;
        self
    }

    pub fn with_intercompany(
        mut self,
        transactions: Vec<IntercompanyTransaction>,
    ) -> ConsolidationRequest {
        self.intercompany_transactions = transactions;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConsolidationResult {
    pub parent_company_id: String,
    pub period: String,
    pub consolidated_revenue: Value,
    pub consolidated_profit: Value,
    pub consolidated_balance_sheet: Value,
    /// Only when at least one company sent a cash flow figure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consolidated_cash_flow: Option<Value>,
    pub goodwill_recognized: Value,
    pub elimination_count: usize,
    pub missing_figures: Vec<MissingFigure>,
}

const CASH_FLOW: [&str; 4] = [
    "operating_activities",
    "investing_activities",
    "financing_activities",
    "effect_of_exchange_rate",
];

/// Adds figures up over the companies and remembers which ones were not there.
struct Totals<'a> {
    request: &'a ConsolidationRequest,
    missing: Vec<MissingFigure>,
}

impl Totals<'_> {
    fn note(&mut self, company: &str, figure: &str) {
        let missing = MissingFigure {
            company: company.to_string(),
            figure: figure.to_string(),
        };
        if !self.missing.contains(&missing) {
            self.missing.push(missing);
        }
    }

    fn parent(&mut self, figure: &str) -> Option<Money> {
        let request = self.request;
        let found = request.parent.figures.get(figure).cloned();
        if found.is_none() {
            self.note(&request.parent_company_id, figure);
        }
        found
    }

    /// One figure for each subsidiary, in the order they were sent.
    fn each(
        &mut self,
        figure: &str,
        read: impl Fn(&SubsidiaryFinancials) -> Option<Money>,
    ) -> Vec<Option<Money>> {
        let request = self.request;
        let mut found = Vec::with_capacity(request.subsidiaries.len());
        for subsidiary in &request.subsidiaries {
            let amount = read(subsidiary);
            if amount.is_none() {
                self.note(&subsidiary.subsidiary_id, figure);
            }
            found.push(amount);
        }
        found
    }

    /// The parent and every subsidiary in full, or nothing when one of them did not say.
    fn whole_group(&mut self, figure: &str) -> Option<Money> {
        let parent = self.parent(figure);
        let subsidiaries = added(&self.each(figure, |one| one.figures.get(figure).cloned()));
        Some(parent?.plus(&subsidiaries?))
    }

    /// Whether any company sent one of these.
    fn anyone_sent(&self, figures: &[&str]) -> bool {
        let sent = |held: &Figures| figures.iter().any(|figure| held.contains_key(*figure));
        sent(&self.request.parent.figures)
            || self
                .request
                .subsidiaries
                .iter()
                .any(|one| sent(&one.figures))
    }
}

/// The sum, or nothing when a part of it is not known.
fn added(parts: &[Option<Money>]) -> Option<Money> {
    let mut sum = Money::zero();
    for part in parts {
        sum = sum.plus(part.as_ref()?);
    }
    Some(sum)
}

/// Consolidate.
pub fn consolidate(request: &ConsolidationRequest) -> ConsolidationResult {
    let mut totals = Totals {
        request,
        missing: Vec::new(),
    };
    let weighted = |figure: &'static str| {
        move |one: &SubsidiaryFinancials| {
            let amount = one.figures.get(figure)?;
            Some(share_of(amount, &one.ownership_percentage))
        }
    };
    let by_id = |amounts: &[Option<Money>]| -> IndexMap<String, Value> {
        let ids = request.subsidiaries.iter().map(|one| &one.subsidiary_id);
        ids.zip(amounts)
            .map(|(id, amount)| (id.clone(), shown_or_null(amount.as_ref())))
            .collect()
    };

    let sales: Vec<&Money> = request
        .intercompany_transactions
        .iter()
        .filter(|one| one.transaction_type == "sale")
        .map(|one| &one.amount)
        .collect();
    let intercompany_sales = Money::sum(sales);
    let goodwill = Money::sum(request.subsidiaries.iter().map(|one| &one.goodwill));

    // the average percentage of the outside owners is one division, made last so that nothing is lost to it
    let percentages = request
        .subsidiaries
        .iter()
        .map(|one| &one.non_controlling_interests_percentage);
    let percentages = Money::sum(percentages);
    let companies = Money::from_i64(request.subsidiaries.len().max(1) as i64);
    let outside_share = |amount: &Money| share_of(amount, &percentages).over(&companies);

    let parent_revenue = totals.parent("revenue");
    let revenues = totals.each("revenue", weighted("revenue"));
    let revenue = parent_revenue
        .as_ref()
        .zip(added(&revenues))
        .map(|(parent, others)| parent.plus(&others).minus(&intercompany_sales));

    let parent_profit = totals.parent("profit");
    let profits = totals.each("profit", weighted("profit"));
    let nci_profit = added(&profits).map(|others| outside_share(&others));
    let attributable = parent_profit
        .as_ref()
        .zip(added(&profits))
        .zip(nci_profit.as_ref())
        .map(|((parent, others), nci)| parent.plus(&others).minus(nci));

    let assets = totals.whole_group("assets");
    let liabilities = totals.whole_group("liabilities");
    let equity = assets
        .as_ref()
        .zip(liabilities.as_ref())
        .map(|(assets, liabilities)| assets.minus(liabilities));
    let nci_equity = added(&totals.each("equity", SubsidiaryFinancials::equity))
        .map(|others| outside_share(&others));
    let parent_equity = equity
        .as_ref()
        .zip(nci_equity.as_ref())
        .map(|(whole, nci)| whole.minus(nci));

    let mut sheet = Map::new();
    let mut line = |name: &str, amount: Option<&Money>| {
        sheet.insert(name.to_string(), shown_or_null(amount));
    };
    line("total_assets", assets.as_ref());
    line("total_liabilities", liabilities.as_ref());
    line("equity_attributable_to_parent", parent_equity.as_ref());
    line("non_controlling_interests", nci_equity.as_ref());
    line("total_equity", equity.as_ref());
    for pair in [
        ["non_current_assets", "current_assets"],
        ["non_current_liabilities", "current_liabilities"],
    ] {
        if totals.anyone_sent(&pair) {
            for figure in pair {
                line(figure, totals.whole_group(figure).as_ref());
            }
        }
    }

    let consolidated_cash_flow = totals.anyone_sent(&CASH_FLOW).then(|| {
        let amounts = CASH_FLOW.map(|figure| totals.whole_group(figure));
        let mut flow: Map<String, Value> = CASH_FLOW
            .iter()
            .zip(&amounts)
            .map(|(figure, amount)| (figure.to_string(), shown_or_null(amount.as_ref())))
            .collect();
        let net = shown_or_null(added(&amounts).as_ref());
        flow.insert("net_increase_in_cash".to_string(), net);
        Value::Object(flow)
    });

    ConsolidationResult {
        parent_company_id: request.parent_company_id.clone(),
        period: request.period.clone(),
        consolidated_revenue: json!({
            "parent_revenue": shown_or_null(parent_revenue.as_ref()),
            "subsidiary_revenues": by_id(&revenues),
            "intercompany_sales_elimination": shown(&intercompany_sales),
            "consolidated_revenue": shown_or_null(revenue.as_ref()),
        }),
        consolidated_profit: json!({
            "parent_profit": shown_or_null(parent_profit.as_ref()),
            "subsidiary_profits": by_id(&profits),
            "nci_share": shown_or_null(nci_profit.as_ref()),
            "attributable_to_parent": shown_or_null(attributable.as_ref()),
        }),
        consolidated_balance_sheet: Value::Object(sheet),
        consolidated_cash_flow,
        goodwill_recognized: shown(&goodwill),
        elimination_count: request.intercompany_transactions.len(),
        missing_figures: totals.missing,
    }
}

// ---- the payload ---------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
struct SubsidiaryInput {
    subsidiary_id: String,
    #[serde(default)]
    subsidiary_name: String,
    #[serde(default)]
    name: String,
    ownership_percentage: Money,
    #[serde(default)]
    non_controlling_interests_percentage: Option<Money>,
    #[serde(default)]
    goodwill: Option<Money>,
    #[serde(default)]
    nci_fair_value: Option<Money>,
    /// The figures by name. The five main ones may also stand beside it.
    #[serde(default)]
    financial_data: BTreeMap<String, Option<Money>>,
    #[serde(default)]
    revenue: Option<Money>,
    #[serde(default)]
    profit: Option<Money>,
    #[serde(default)]
    assets: Option<Money>,
    #[serde(default)]
    liabilities: Option<Money>,
    #[serde(default)]
    equity: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct IntercompanyInput {
    #[serde(default)]
    description: String,
    #[serde(default)]
    transaction_type: Option<String>,
    amount: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct StatementInput {
    parent_company_id: String,
    #[serde(default)]
    period: String,
    /// The parent's own figures by name. The four main ones may also be sent as `parent_revenue` and so on.
    #[serde(default)]
    parent_financial_data: BTreeMap<String, Option<Money>>,
    #[serde(default)]
    parent_revenue: Option<Money>,
    #[serde(default)]
    parent_profit: Option<Money>,
    #[serde(default)]
    parent_assets: Option<Money>,
    #[serde(default)]
    parent_liabilities: Option<Money>,
    #[serde(default)]
    goodwill_amortization: Option<Money>,
    #[serde(default)]
    subsidiaries: Vec<SubsidiaryInput>,
    #[serde(default)]
    intercompany_transactions: Vec<IntercompanyInput>,
    #[serde(default = "yes")]
    minority_interest: bool,
}

fn yes() -> bool {
    true
}

/// The figures that were given. One sent in both places is taken from beside the list.
fn given<const N: usize>(
    listed: &BTreeMap<String, Option<Money>>,
    beside: [(&str, &Option<Money>); N],
) -> Figures {
    let listed = listed.iter().map(|(name, amount)| (name.as_str(), amount));
    listed
        .chain(beside)
        .filter_map(|(name, amount)| Some((name.to_string(), amount.clone()?)))
        .collect()
}

impl StatementInput {
    fn read(payload: &Value) -> Result<StatementInput, String> {
        serde_json::from_value(payload.clone()).map_err(|e| format!("invalid request: {e}"))
    }

    /// The request the library works in. A transaction without a type gets `kind`.
    fn request(&self, kind: &str) -> Result<ConsolidationRequest, String> {
        let mut subsidiaries = Vec::with_capacity(self.subsidiaries.len());
        for one in &self.subsidiaries {
            let owned = &one.ownership_percentage;
            // what the group does not own belongs to others, unless the caller says otherwise
            let outside = match &one.non_controlling_interests_percentage {
                Some(stated) => stated.clone(),
                None => Money::from_i64(100).minus(owned),
            };
            check_percentage("ownership_percentage", owned)?;
            check_percentage("non_controlling_interests_percentage", &outside)?;
            let name = if one.subsidiary_name.is_empty() {
                &one.name
            } else {
                &one.subsidiary_name
            };
            subsidiaries.push(SubsidiaryFinancials {
                subsidiary_id: one.subsidiary_id.clone(),
                name: name.clone(),
                ownership_percentage: owned.clone(),
                non_controlling_interests_percentage: outside,
                goodwill: one.goodwill.clone().unwrap_or_default(),
                nci_fair_value: one.nci_fair_value.clone(),
                figures: given(
                    &one.financial_data,
                    [
                        ("revenue", &one.revenue),
                        ("profit", &one.profit),
                        ("assets", &one.assets),
                        ("liabilities", &one.liabilities),
                        ("equity", &one.equity),
                    ],
                ),
            });
        }
        let parent = ParentFinancials {
            figures: given(
                &self.parent_financial_data,
                [
                    ("revenue", &self.parent_revenue),
                    ("profit", &self.parent_profit),
                    ("assets", &self.parent_assets),
                    ("liabilities", &self.parent_liabilities),
                ],
            ),
        };
        let transactions =
            self.intercompany_transactions
                .iter()
                .map(|one| IntercompanyTransaction {
                    description: one.description.clone(),
                    transaction_type: one.transaction_type.clone().unwrap_or(kind.to_string()),
                    amount: one.amount.clone(),
                });
        Ok(
            ConsolidationRequest::new(&self.parent_company_id, &self.period, parent)
                .with_subsidiaries(subsidiaries)
                .with_intercompany(transactions.collect()),
        )
    }
}

/// The consolidated figures alone. A transaction without a type is a sale.
pub fn consolidate_from_json(payload: &Value) -> Result<Value, String> {
    let request = StatementInput::read(payload)?.request("sale")?;
    serde_json::to_value(consolidate(&request)).map_err(|e| e.to_string())
}

/// `/calc/consolidation`: the same figures, with the outside owners' part under its older names. A transaction without a
/// type is counted and not taken off the revenue.
pub fn consolidate_statement_from_json(payload: &Value) -> Result<Value, String> {
    let input = StatementInput::read(payload)?;
    let request = input.request("")?;
    let mut body = serde_json::to_value(consolidate(&request)).map_err(|e| e.to_string())?;

    // reported beside the profit and not taken off it
    if let Some(charge) = &input.goodwill_amortization {
        body["consolidated_profit"]["goodwill_amortization"] = shown(charge);
    }
    body["minority_interest"] = if input.minority_interest {
        body["consolidated_balance_sheet"]["non_controlling_interests"].clone()
    } else {
        shown(&Money::zero())
    };
    // the value of the outside owners' part, only when every company that has them was valued
    let has_others = |one: &&SubsidiaryFinancials| {
        !one.non_controlling_interests_percentage.is_zero() || one.nci_fair_value.is_some()
    };
    let values: Vec<Option<Money>> = request
        .subsidiaries
        .iter()
        .filter(has_others)
        .map(|one| one.nci_fair_value.clone())
        .collect();
    if let (Some(value), false) = (added(&values), values.is_empty()) {
        body["nci_at_fair_value"] = shown(&value);
    }
    Ok(body)
}
