//! The shape of a written register. Figures and days are text, and a field nobody knows is refused rather than passed over.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

/// Every list of a [`CurrencyRegistry`](crate::registry::CurrencyRegistry).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegisterDocument {
    pub(super) currencies: Vec<CurrencyRow>,
    pub(super) changes: Vec<ChangeRow>,
    pub(super) usages: Vec<UsageRow>,
    pub(super) unions: Vec<UnionRow>,
    pub(super) issuers: Vec<IssuerRow>,
    pub(super) notes_and_coins: Vec<PieceRow>,
    pub(super) cash_steps: Vec<StepRow>,
    pub(super) exchanges: Vec<ExchangeRow>,
    pub(super) signs: Vec<SignRow>,
    pub(super) names: Vec<NameRow>,
    pub(super) other_names: Vec<OtherNameRow>,
    pub(super) digital_forms: Vec<DigitalFormRow>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Days {
    pub first: Option<String>,
    pub last: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Units {
    Places(u8),
    Parts(NonZeroU32),
    NotApplicable,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CurrencyRow {
    pub identity: String,
    pub edition: u32,
    pub code: String,
    pub number: Option<u16>,
    pub name: String,
    pub class: String,
    pub divided: Units,
    pub used: Days,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeRow {
    pub from: String,
    pub to: String,
    pub old_units_for_one: String,
    pub effective: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct UsageRow {
    pub place: String,
    pub currency: String,
    pub role: String,
    pub used: Days,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct UnionRow {
    pub name: String,
    pub currency: String,
    pub members: Vec<MemberRow>,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MemberRow {
    pub place: String,
    pub member: Days,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct IssuerRow {
    pub currency: String,
    pub name: String,
    pub kind: String,
    pub issues: Days,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PieceRow {
    pub currency: String,
    pub kind: String,
    pub face: String,
    pub series: String,
    pub accepted: Days,
    pub last_issued: Option<String>,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct StepRow {
    pub currency: String,
    pub place: String,
    pub step: String,
    pub used: Days,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExchangeRow {
    pub currency: String,
    pub at: String,
    pub first: String,
    pub last: Option<String>,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SignRow {
    pub currency: String,
    pub sign: String,
    pub short: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct NameRow {
    pub currency: String,
    pub language: String,
    pub one: String,
    pub many: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OtherNameRow {
    pub currency: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DigitalFormRow {
    pub currency: String,
    pub name: String,
    pub place: String,
    pub first: Option<String>,
    pub source: String,
}
