//! Which of a Book's accounts is for what.
//!
//! Every journal, the suspense ledger, depreciation and the money accounts ask this one question, so they cannot disagree
//! about where a posting goes. The role a Book gives an account decides it, never the account's name; a Book opened before
//! roles existed still answers by name, so an older Book is never made to reconfigure itself to keep working.

use serde_json::Value;
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, LEDGER_ACCOUNT};

/// The chart a Book keeps, read through the store so every caller reads the same rows.
fn accounts<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    Records::new(graph, LEDGER_ACCOUNT).all_or_page(scope, 2000)
}

/// An account the Book already keeps, named by the caller, or the one its chart sets aside for this purpose.
///
/// Every journal needs the same three answers: is the account the caller named really in this Book's chart, does the chart
/// have an account carrying this role, and what does the chart call an account at all. They live here rather than in each
/// journal so a refusal about a missing account reads the same wherever it comes from.
///
/// The role, not the name, decides which account a journal posts to. A business that calls its sales account "Turnover",
/// or a Book written in another language, must not be told it has no account for sales: the chart says which account is
/// for sales, and a person can move that role to whichever account they keep. A Book opened before roles existed still
/// answers by name, so an older Book is never made to reconfigure itself to keep working.
pub fn account_named<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
    key: &str,
    purpose: &str,
    kind: &str,
) -> Result<String, StoreError> {
    account_for_purpose(graph, scope, &text(payload, key), purpose, kind)
}

/// The account this Book keeps for a purpose: the one the caller named, the one carrying the role, or - for a Book
/// opened before roles existed - the one called this.
///
/// This is the one function that answers "which of this Book's accounts is for this purpose", so every journal, the
/// suspense ledger and the money accounts themselves cannot disagree about it. `kind` is the account type the purpose
/// must sit in, because a purpose found in the wrong element would post to a liability that should be an asset.
pub fn account_for_purpose<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    named: &str,
    purpose: &str,
    kind: &str,
) -> Result<String, StoreError> {
    let accounts = accounts(graph, scope)?;
    if !named.trim().is_empty() {
        if !accounts
            .iter()
            .any(|account| field(account, "account_number") == named.trim())
        {
            return Err(refused(&format!(
                "Account {named} is not in this Book's chart, so nothing can be posted to it."
            )));
        }
        return Ok(named.trim().to_string());
    }
    let wanted = purpose.trim().to_lowercase();
    let held = accounts
        .iter()
        .find(|account| {
            (kind.is_empty() || field(account, "account_type") == kind)
                && field(account, "role").eq_ignore_ascii_case(&wanted)
        })
        .or_else(|| {
            // a Book opened before the chart carried roles: its accounts are still found by what they are called, by the
            // whole purpose first and then by the element it belongs to, so `depreciation_expense` still finds the
            // account an older chart calls Depreciation
            let words = wanted.replace('_', " ");
            let element = words.split(' ').next().unwrap_or(&words).to_string();
            let roleless = |account: &&Value| field(account, "role").trim().is_empty();
            accounts
                .iter()
                .filter(|account| kind.is_empty() || field(account, "account_type") == kind)
                .find(|account| {
                    roleless(account) && account_name(account).to_lowercase().contains(&words)
                })
                .or_else(|| {
                    accounts
                        .iter()
                        .filter(|account| kind.is_empty() || field(account, "account_type") == kind)
                        .find(|account| {
                            roleless(account)
                                && account_name(account).to_lowercase().contains(&element)
                        })
                })
        });
    held.map(|account| field(account, "account_number").to_string())
        .ok_or_else(|| match never_opened(&wanted) {
            // a control account, a money account or the owners' own: a posting never invents one, and the person is told
            // which setting is missing rather than asked for an account number (ADR-015)
            Some(setting) => refused(&format!(
                "Set {setting} for this Book before recording this. Choose the account in Chart of accounts and give it \
                 that purpose, or add one."
            )),
            None => refused(&format!(
                "This Book has no account set aside for {wanted}, so say which account it belongs in."
            )),
        })
}

/// The purposes a posting never opens an account for, with the words for the setting a person makes instead.
///
/// Other ledgers reconcile against a control account, so an invented one breaks a reconciliation that cannot then be seen
/// to be broken; a money account is the Book's own registration of where its money is; and the owners' accounts state what
/// they put in and kept. Each is declared by a person, never by a posting (ADR-015).
pub const NEVER_OPENED: [(&str, &str); 13] = [
    ("receivable", "the receivables control account"),
    ("payable", "the payables control account"),
    ("tax_payable", "the account tax owed is kept in"),
    ("suspense", "the suspense account"),
    ("inventory", "the inventory control account"),
    ("net_pay_payable", "the account net pay owed is kept in"),
    (
        "statutory_payable",
        "the account statutory deductions owed are kept in",
    ),
    ("cash", "a cash account"),
    ("bank", "a bank account"),
    ("equity", "the owners' equity account"),
    ("retained_earnings", "the retained earnings account"),
    ("share_capital", "the share capital account"),
    ("share_premium", "the share premium account"),
];

/// The setting a person makes for a purpose no posting may open, or nothing when a posting may open it.
pub fn never_opened(purpose: &str) -> Option<&'static str> {
    NEVER_OPENED
        .iter()
        .find(|(role, _)| role.eq_ignore_ascii_case(purpose.trim()))
        .map(|(_, setting)| *setting)
}

/// The thousands a Book numbers one kind of account in: the block most of its accounts of that kind already sit in, so a
/// Book that numbers its own way keeps its own convention, or the usual block when it holds none of that kind yet. An
/// expense may use two blocks when the Book holds none, 5xxx and 6xxx, as the usual chart does.
pub fn band(chart: &[Value], kind: &str) -> Option<std::ops::Range<u32>> {
    let mut blocks: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
    for account in chart
        .iter()
        .filter(|account| field(account, "account_type") == kind)
    {
        if let Ok(number) = field(account, "account_number").trim().parse::<u32>() {
            *blocks.entry(number / 1000).or_insert(0) += 1;
        }
    }
    if let Some((block, _)) = blocks
        .iter()
        .max_by(|one, two| one.1.cmp(two.1).then(two.0.cmp(one.0)))
    {
        let first = block * 1000;
        return Some(first..first + 1000);
    }
    match kind {
        "asset" => Some(1000..2000),
        "liability" => Some(2000..3000),
        "equity" => Some(3000..4000),
        "revenue" => Some(4000..5000),
        "expense" => Some(5000..7000),
        _ => None,
    }
}

/// An account a posting would open: what it will be called and numbered, and the purpose it is kept for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening {
    /// One id for one purpose, or one name, in one Book, so two postings that need it together open it once.
    pub id: String,
    pub number: String,
    pub name: String,
    pub account_type: String,
    pub normal_balance: String,
    pub role: String,
}

impl Opening {
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "account_number": self.number, "name": self.name, "account_type": self.account_type,
            "normal_balance": self.normal_balance, "role": self.role, "provisional": true,
        })
    }
}

/// Plan the account a posting needs and the Book lacks, without writing anything: its number is the `preferred` one when
/// that is free and in the band, or the first free one in the band after it. A purpose no posting may open is refused,
/// naming the setting.
pub fn plan_opening(
    chart: &[Value],
    book: &str,
    name: &str,
    kind: &str,
    role: &str,
    preferred: Option<&str>,
) -> Result<Opening, StoreError> {
    if let Some(setting) = never_opened(role) {
        return Err(refused(&format!(
            "Set {setting} for this Book before recording this. Choose the account in Chart of accounts and give it that \
             purpose, or add one."
        )));
    }
    let Some(band) = band(chart, kind) else {
        return Err(refused(&format!(
            "An account of the kind {kind} cannot be opened by a posting. Say which account this belongs in."
        )));
    };
    let taken: std::collections::BTreeSet<u32> = chart
        .iter()
        .filter_map(|account| field(account, "account_number").trim().parse::<u32>().ok())
        .collect();
    let start = preferred
        .and_then(|number| number.trim().parse::<u32>().ok())
        .filter(|number| band.contains(number))
        .unwrap_or(band.start);
    let Some(number) = (start..band.end)
        .chain(band.start..start)
        .find(|number| !taken.contains(number))
    else {
        return Err(refused(&format!(
            "Every number from {} to {} is taken, so no account can be opened for this. Say which account it belongs in.",
            band.start,
            band.end - 1
        )));
    };
    let key: String = if role.trim().is_empty() {
        name.trim()
            .to_lowercase()
            .chars()
            .map(|letter| {
                if letter.is_alphanumeric() {
                    letter
                } else {
                    '-'
                }
            })
            .collect()
    } else {
        role.trim().to_string()
    };
    Ok(Opening {
        id: format!("{book}-account-{key}"),
        number: number.to_string(),
        name: name.trim().to_string(),
        account_type: kind.to_string(),
        normal_balance: if matches!(kind, "asset" | "expense") {
            "debit"
        } else {
            "credit"
        }
        .to_string(),
        role: role.trim().to_string(),
    })
}

/// Open a planned account, marked provisional so a person can find it, rename it, merge it or move its balance. Two
/// postings that open the same account at once open it once: the second finds the first's and answers its number.
pub fn open<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    opening: &Opening,
    normal_balance: Option<&str>,
) -> Result<String, StoreError> {
    let records = Records::new(graph, LEDGER_ACCOUNT);
    let written = records.create(
        scope,
        &serde_json::json!({
            "id": opening.id,
            "account_number": opening.number,
            "name": opening.name,
            "account_type": opening.account_type,
            "normal_balance": normal_balance.unwrap_or(&opening.normal_balance),
            "role": opening.role,
            "description": "opened by the first posting that needed it",
            "provisional": true,
            "parent_account_number": Value::Null,
            "created_at": "",
            "updated_at": "",
        }),
    );
    match written {
        Ok(_) => Ok(opening.number.clone()),
        Err(error) => {
            let held = accounts(graph, scope)?;
            let same = held.iter().find(|row| {
                field(row, "id") == opening.id
                    || (!opening.role.is_empty() && field(row, "role") == opening.role)
            });
            match same {
                Some(row) => Ok(field(row, "account_number").to_string()),
                None => Err(error),
            }
        }
    }
}

/// What the chart calls an account: its own records say `name`, a ledger view says `account_name`, and both are one fact.
pub fn account_name(account: &Value) -> String {
    let named = field(account, "account_name");
    if named.trim().is_empty() {
        field(account, "name").to_string()
    } else {
        named.to_string()
    }
}
