//! A trial balance from a list of accounts, and what an adjustment does to it.
//!
//! An account stands on the side it has more on, whatever its kind. A loan is a credit, and one that was paid twice is a debit.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{as_sent, read};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Account {
    #[serde(default)]
    account_name: Option<String>,
    #[serde(default)]
    account_type: Option<String>,
    #[serde(default)]
    debit_balance: Option<Money>,
    #[serde(default)]
    credit_balance: Option<Money>,
}

impl Account {
    fn debit(&self) -> Money {
        self.debit_balance.clone().unwrap_or_default()
    }

    fn credit(&self) -> Money {
        self.credit_balance.clone().unwrap_or_default()
    }

    fn kind(&self) -> &str {
        self.account_type.as_deref().unwrap_or_default()
    }
}

/// The accounts, sent alone or under `accounts`, and each of them as it was sent.
fn accounts(payload: &Value) -> Result<(Vec<Account>, &[Value]), String> {
    let list = payload.get("accounts").unwrap_or(payload);
    let sent = list
        .as_array()
        .ok_or_else(|| "accounts is needed, as a list".to_string())?;
    Ok((read(list)?, sent))
}

/// The trial balance. It agrees when the two sides are the same to the last digit.
///
/// Until 2026-12-26 sides that were less than a cent apart agreed, and an amount that could not be read was zero.
pub fn generate_from_json(payload: &Value) -> Result<Value, String> {
    let (accounts, _) = accounts(payload)?;
    Ok(balance(&accounts))
}

fn balance(accounts: &[Account]) -> Value {
    let (mut debits, mut credits) = (Money::zero(), Money::zero());
    let mut rows = Vec::with_capacity(accounts.len());
    for account in accounts {
        let net = account.debit().minus(&account.credit());
        let (debit, credit) = if net.is_negative() {
            (Money::zero(), net.negate())
        } else {
            (net, Money::zero())
        };
        rows.push(json!({
            "account_name": account.account_name.as_deref().unwrap_or("Unknown"),
            "account_type": account.kind(),
            "debit": as_sent(&debit),
            "credit": as_sent(&credit),
        }));
        debits = debits.plus(&debit);
        credits = credits.plus(&credit);
    }
    let apart = debits.minus(&credits);
    json!({
        "trial_balance": rows,
        "total_debits": as_sent(&debits),
        "total_credits": as_sent(&credits),
        "is_balanced": apart.is_zero(),
        "difference": as_sent(&apart),
        "status": if apart.is_zero() { "Agree" } else { "Disagree - Check balances" },
    })
}

#[derive(Debug, Clone, Deserialize)]
struct Totals {
    total_debits: Money,
    total_credits: Money,
}

/// Whether two totals agree. Both are needed.
pub fn validate_from_json(payload: &Value) -> Result<Value, String> {
    let totals: Totals = read(payload)?;
    let apart = totals.total_debits.minus(&totals.total_credits).abs();
    let difference = as_sent(&apart);
    Ok(json!({
        "total_debits": as_sent(&totals.total_debits),
        "total_credits": as_sent(&totals.total_credits),
        "is_valid": apart.is_zero(),
        "message": if apart.is_zero() {
            "Trial balance agrees".to_string()
        } else {
            format!("Trial balance disagrees by {}", difference.as_str().unwrap_or_default())
        },
        "difference": difference,
    }))
}

/// The accounts by kind, each kind with what it comes to on its own side. One of no known kind is under `unclassified`, as a
/// debit.
///
/// Until 2026-12-26 the debit and the credit of an account were added together, so a loan of 400 with 100 paid back came to
/// 500, and an account of no known kind was left out without a word.
pub fn classification_summary_from_json(payload: &Value) -> Result<Value, String> {
    let (accounts, sent) = accounts(payload)?;
    let mut out = Map::new();
    let mut unknown: Vec<bool> = vec![true; sent.len()];
    let kinds = [
        ("assets", "asset", true),
        ("liabilities", "liability", false),
        ("equity", "equity", false),
        ("revenues", "revenue", false),
        ("expenses", "expense", true),
    ];
    for (section, kind, on_debit) in kinds {
        let mut section_accounts = Vec::new();
        let mut total = Money::zero();
        for (index, account) in accounts.iter().enumerate() {
            if account.kind() == kind {
                unknown[index] = false;
                section_accounts.push(&sent[index]);
                total = total.plus(&account.debit()).minus(&account.credit());
            }
        }
        let total = if on_debit { total } else { total.negate() };
        out.insert(
            section.to_string(),
            json!({ "accounts": section_accounts, "total": as_sent(&total) }),
        );
    }
    let left = || {
        accounts
            .iter()
            .zip(sent)
            .zip(&unknown)
            .filter(|(_, unknown)| **unknown)
    };
    let total = left().fold(Money::zero(), |total, ((account, _), _)| {
        total.plus(&account.debit()).minus(&account.credit())
    });
    let left: Vec<&Value> = left().map(|((_, sent), _)| sent).collect();
    out.insert(
        "unclassified".to_string(),
        json!({ "accounts": left, "total": as_sent(&total) }),
    );
    Ok(Value::Object(out))
}

#[derive(Debug, Clone, Deserialize)]
struct Adjustment {
    #[serde(default)]
    account_name: Option<String>,
    #[serde(default)]
    account_type: Option<String>,
    #[serde(default)]
    debit: Money,
    #[serde(default)]
    credit: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct AdjustedRequest {
    #[serde(default)]
    pre_adjustment: Vec<Account>,
    #[serde(default)]
    adjustments: Vec<Adjustment>,
}

/// The trial balance after the adjustments.
///
/// Each one goes to the first account of its name. When there is none it makes a new account, of the kind the adjustment says.
pub fn adjusted_from_json(payload: &Value) -> Result<Value, String> {
    let request: AdjustedRequest = read(payload)?;
    let mut book = request.pre_adjustment;
    for change in request.adjustments {
        match book
            .iter_mut()
            .find(|account| account.account_name == change.account_name)
        {
            Some(account) => {
                account.debit_balance = Some(account.debit().plus(&change.debit));
                account.credit_balance = Some(account.credit().plus(&change.credit));
            }
            None => book.push(Account {
                account_name: change.account_name,
                account_type: change.account_type,
                debit_balance: Some(change.debit),
                credit_balance: Some(change.credit),
            }),
        }
    }
    Ok(balance(&book))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, kind: &str, debit: &str, credit: &str) -> Value {
        json!({ "account_name": name, "account_type": kind, "debit": debit, "credit": credit })
    }

    #[test]
    fn a_book_agrees_and_one_that_has_gone_past_zero_changes_sides() {
        let out = generate_from_json(&json!([
            { "account_name": "Cash", "account_type": "asset", "debit_balance": 900, "credit_balance": 100 },
            { "account_name": "Loan", "account_type": "liability", "debit_balance": 100, "credit_balance": 900 },
            { "account_name": "Bank", "account_type": "asset", "credit_balance": 350 },
            { "account_name": "Supplier", "account_type": "liability", "debit_balance": 350 }
        ]))
        .unwrap();
        assert_eq!(
            out["trial_balance"],
            json!([
                row("Cash", "asset", "800.00", "0.00"),
                row("Loan", "liability", "0.00", "800.00"),
                row("Bank", "asset", "0.00", "350.00"),
                row("Supplier", "liability", "350.00", "0.00"),
            ])
        );
        assert_eq!(out["total_debits"], "1150.00");
        assert_eq!(out["total_credits"], "1150.00");
        assert_eq!(out["status"], "Agree");
    }

    #[test]
    fn less_than_a_cent_is_still_a_difference() {
        let out = generate_from_json(&json!({ "accounts": [
            { "account_name": "Cash", "debit_balance": "123456789012345678901.005" },
            { "account_name": "Loan", "credit_balance": "123456789012345678901" }
        ] }))
        .unwrap();
        assert_eq!(out["difference"], "0.005");
        assert_eq!(out["is_balanced"], false);
        assert_eq!(out["trial_balance"][0]["account_type"], "");
    }

    #[test]
    fn a_list_and_amounts_that_can_be_read_are_needed() {
        assert!(generate_from_json(&json!({}))
            .unwrap_err()
            .contains("accounts"));
        assert!(generate_from_json(&json!([{ "debit_balance": "much" }])).is_err());
        assert!(validate_from_json(&json!({ "total_debits": 5 }))
            .unwrap_err()
            .contains("total_credits"));
    }

    #[test]
    fn two_totals_beside_each_other() {
        let out =
            validate_from_json(&json!({ "total_debits": 1000, "total_credits": 995.5 })).unwrap();
        assert_eq!(out["difference"], "4.50");
        assert_eq!(out["is_valid"], false);
        assert_eq!(out["message"], "Trial balance disagrees by 4.50");
        let out =
            validate_from_json(&json!({ "total_debits": 5, "total_credits": "5.00" })).unwrap();
        assert_eq!(out["message"], "Trial balance agrees");
    }

    #[test]
    fn each_kind_comes_to_what_is_left_of_it() {
        let loan = json!({ "account_name": "Loan", "account_type": "liability", "debit_balance": 100,
                           "credit_balance": 400 });
        let odd = json!({ "account_name": "Suspense", "debit_balance": 30 });
        let out = classification_summary_from_json(&json!([loan, odd])).unwrap();
        assert_eq!(
            out["liabilities"],
            json!({ "accounts": [loan], "total": "300.00" })
        );
        assert_eq!(
            out["unclassified"],
            json!({ "accounts": [odd], "total": "30.00" })
        );
        assert_eq!(out["assets"], json!({ "accounts": [], "total": "0.00" }));
    }

    #[test]
    fn an_adjustment_goes_to_the_first_account_of_its_name() {
        let out = adjusted_from_json(&json!({
            "pre_adjustment": [
                { "account_name": "Rent", "account_type": "expense", "debit_balance": 100 },
                { "account_name": "Rent", "account_type": "expense", "debit_balance": 100 }
            ],
            "adjustments": [
                { "account_name": "Rent", "debit": 50 },
                { "account_name": "Accruals", "account_type": "liability", "credit": 50 },
                { "account_name": "New", "debit": 75 }
            ]
        }))
        .unwrap();
        assert_eq!(
            out["trial_balance"],
            json!([
                row("Rent", "expense", "150.00", "0.00"),
                row("Rent", "expense", "100.00", "0.00"),
                row("Accruals", "liability", "0.00", "50.00"),
                row("New", "", "75.00", "0.00"),
            ])
        );
        assert_eq!(out["difference"], "275.00");
    }
}
