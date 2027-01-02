//! What the checks read: the Book's journal at one cut, its chart, and what the ledger's owners say about the stamps, the entries
//! expected, the periods closed, the corrections made and the figures kept elsewhere. Evidence a check needs and was not given makes
//! that check indeterminate, never a pass.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::Money;

use crate::foundation::ServiceScope;
use crate::journal_read::journal_reader::Journal;

/// What the owner of the stamps found walking the Book's chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainEvidence {
    pub valid: bool,
    pub entries_checked: usize,
    pub problems: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Period {
    pub from: String,
    pub until: String,
    /// When it was closed, if it was.
    pub closed_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountFigure {
    pub account: String,
    pub currency: String,
    pub opening: Money,
    pub closing: Money,
}

/// A figure kept outside the journal, such as a stored balance, and the entries it was made from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    pub name: String,
    pub through_entries: usize,
    pub net_by_account: BTreeMap<String, Money>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub scope: ServiceScope,
    pub cut: u64,
    pub journal: Journal,
    pub chart: BTreeSet<String>,
    pub chain: Option<ChainEvidence>,
    pub expected_entries: Option<Vec<String>>,
    pub periods: Option<Vec<Period>>,
    /// Corrections as (the correcting entry, the entry it corrects).
    pub corrections: Option<Vec<(String, String)>>,
    pub accounts: Option<Vec<AccountFigure>>,
    pub projections: Option<Vec<Projection>>,
}

impl Evidence {
    pub fn of_journal(
        scope: ServiceScope,
        cut: u64,
        journal: Journal,
        chart: BTreeSet<String>,
    ) -> Self {
        Self {
            scope,
            cut,
            journal,
            chart,
            chain: None,
            expected_entries: None,
            periods: None,
            corrections: None,
            accounts: None,
            projections: None,
        }
    }
}
