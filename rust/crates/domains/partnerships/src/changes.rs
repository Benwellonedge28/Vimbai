#![forbid(unsafe_code)]
//! partnership-changes-service: what happens when a partner joins, leaves, or dies.
//!
//! A change is a record: which partnership, which partner, what they were owed, and whether it has been settled. The
//! money the departing partner is owed is worked out here, never taken from the caller, so the record and its total
//! cannot disagree.
//!
//! Behaviours kept as shipped, each pinned by a test:
//!
//! * an admission's journal drafts are kept with the change: one for the capital brought in, one for goodwill when
//!   any was paid, and the capital draft is skipped when the partner brought nothing;
//! * a retirement is owed capital, current account and goodwill added together, and has a single draft;
//! * a death is owed capital and current account, with no goodwill added, and its note names the executor;
//! * settling a change the caller does not hold is a miss, and settling twice is allowed - the service never checked
//!   the state it was coming from;
//! * goodwill a newcomer pays goes to the partners already there, and goodwill paid to a leaver comes from the partners
//!   who stay, by the shares sent, so every draft has two equal sides;
//! * the listing filters by change type and by partnership, reporting rows under `changes` with their count.

use serde_json::{json, Value};

use vimbai_common::Money;
use vimbai_store::amounts::{amount_on, wire};
use vimbai_store::read::{field, optional, refused, text};
use vimbai_store::write::remember;
use vimbai_store::{BookScope, Graph, Records, StoreError, PARTNER_CHANGE};

/// The accounts the drafts name.
const CASH: &str = "1000";
const PARTNER_CAPITAL: &str = "3000";
const PARTNER_CURRENT: &str = "3100";

/// A line on the debit side. An amount below zero is a line on the other side: an overdrawn account is credited.
fn debit(account: &str, description: &str, amount: &Money) -> Value {
    let zero = Money::zero();
    let (debit, credit) = if amount.is_negative() {
        (zero, amount.negate())
    } else {
        (amount.clone(), zero)
    };
    json!({"account_code": account, "description": description, "debit": wire(&debit), "credit": wire(&credit)})
}

fn credit(account: &str, description: &str, amount: &Money) -> Value {
    debit(account, description, &amount.negate())
}

/// An amount shared among the partners listed under `key`, by their `share_pct`, so that the parts add up to it. When
/// nobody is listed it stays one line for all of them.
fn shared(
    payload: &Value,
    key: &str,
    everybody: &str,
    amount: &Money,
) -> Result<Vec<(String, Money)>, StoreError> {
    let partners = match payload.get(key) {
        None | Some(Value::Null) => &[][..],
        Some(Value::Array(partners)) => partners,
        Some(_) => return Err(refused(&format!("{key} has to be a list"))),
    };
    if partners.is_empty() {
        return Ok(vec![(
            format!("Partner Capital - {everybody}"),
            amount.clone(),
        )]);
    }
    let mut weights = Vec::new();
    for partner in partners {
        let share = amount_on(partner, "share_pct")?;
        if share.is_negative() {
            return Err(refused("share_pct cannot be below zero"));
        }
        weights.push(share);
    }
    if weights.iter().all(Money::is_zero) {
        return Err(refused(&format!("{key} need their share_pct")));
    }
    let mut parts = amount.allocate(&weights, 2);
    // an amount finer than a cent keeps its last digits, on the first partner's part
    let left = amount.minus(&Money::sum(&parts));
    if let Some(first) = parts.first_mut() {
        *first = first.plus(&left);
    }
    Ok(partners
        .iter()
        .zip(parts)
        .map(|(partner, part)| (format!("Partner Capital - {}", text(partner, "name")), part))
        .collect())
}

/// The first eight characters a journal reference carries; ids shorter than that are used whole.
fn short(id: &str) -> String {
    id.chars().take(8).collect()
}

/// `POST /changes/admission`.
pub fn admit(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let name = text(payload, "new_partner_name");
    if name.is_empty() {
        return Err(refused("new_partner_name is required"));
    }
    let partner_id = text(payload, "new_partner_id");
    let admitted_on = text(payload, "admission_date");
    let capital = amount_on(payload, "capital_contribution")?;
    let goodwill = amount_on(payload, "goodwill_paid")?;

    for (amount, named) in [
        (&capital, "capital_contribution"),
        (&goodwill, "goodwill_paid"),
    ] {
        if amount.is_negative() {
            return Err(refused(&format!("{named} cannot be below zero")));
        }
    }

    let mut drafts = Vec::new();
    if !capital.is_zero() {
        drafts.push(json!({
            "date": admitted_on,
            "description": format!("Capital contribution by {name}"),
            "entries": [
                debit(CASH, "Cash/Bank", &capital),
                credit(PARTNER_CAPITAL, &format!("Partner Capital - {name}"), &capital),
            ],
            "reference": format!("ADM-{}", short(&partner_id)),
        }));
    }
    if !goodwill.is_zero() {
        // the newcomer pays for a part of what the partners already there built up, so it is theirs
        let mut entries = vec![debit(CASH, "Cash/Bank", &goodwill)];
        entries.extend(
            shared(payload, "existing_partners", "Existing Partners", &goodwill)?
                .iter()
                .map(|(partner, part)| credit(PARTNER_CAPITAL, partner, part)),
        );
        drafts.push(json!({
            "date": admitted_on,
            "description": "Goodwill premium",
            "entries": entries,
            "reference": format!("GW-{}", short(&partner_id)),
        }));
    }

    let mut body = payload.clone();
    if let Some(fields) = body.as_object_mut() {
        fields.remove("id");
        fields.insert("change_type".into(), json!("admission"));
        fields.insert("journal_entries".into(), Value::Array(drafts));
        // nothing was posted by this engine, so the ids it would have collected stay empty
        fields.insert("journal_entry_ids".into(), json!([]));
    }
    remember(graph, scope, PARTNER_CHANGE, body)
}

/// `POST /changes/retirement`.
pub fn retire(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let name = text(payload, "partner_name");
    if name.is_empty() {
        return Err(refused("partner_name is required"));
    }
    let partner_id = text(payload, "partner_id");
    let capital = amount_on(payload, "capital_balance")?;
    let current = amount_on(payload, "current_account_balance")?;
    let goodwill = amount_on(payload, "goodwill_amount")?;
    let payable = capital.plus(&current).plus(&goodwill);

    let mut entries = vec![
        debit(PARTNER_CAPITAL, "Partner Capital", &capital),
        debit(PARTNER_CURRENT, "Partner Current Account", &current),
    ];
    if !goodwill.is_zero() {
        // the partners who stay buy the leaver's part of the goodwill, so it comes out of their capital
        entries.extend(
            shared(
                payload,
                "remaining_partners",
                "Remaining Partners",
                &goodwill,
            )?
            .iter()
            .map(|(partner, part)| debit(PARTNER_CAPITAL, partner, part)),
        );
    }
    entries.push(credit(CASH, "Cash/Bank", &payable));
    let draft = json!({
        "date": text(payload, "effective_date"),
        "description": format!("Retirement of partner: {name}"),
        "entries": entries,
        "reference": format!("RET-{}", short(&partner_id)),
    });

    let mut body = payload.clone();
    if let Some(fields) = body.as_object_mut() {
        fields.remove("id");
        fields.insert("change_type".into(), json!("retirement"));
        fields.insert("total_payable".into(), wire(&payable));
        fields.insert("journal_entries".into(), json!([draft]));
        fields.insert("journal_entry_ids".into(), json!([]));
    }
    remember(graph, scope, PARTNER_CHANGE, body)
}

/// `POST /changes/death`.
pub fn record_death(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let name = text(payload, "partner_name");
    if name.is_empty() {
        return Err(refused("partner_name is required"));
    }
    let capital = amount_on(payload, "capital_balance")?;
    // no goodwill on a death: what is owed is the two balances
    let payable = capital.plus(&amount_on(payload, "current_account_balance")?);

    let mut body = payload.clone();
    if let Some(fields) = body.as_object_mut() {
        fields.remove("id");
        fields.insert("change_type".into(), json!("death"));
        fields.insert("total_payable".into(), wire(&payable));
        fields.insert(
            "notes".into(),
            json!(format!(
                "Payable to executor: {}",
                text(payload, "executor_name")
            )),
        );
    }
    remember(graph, scope, PARTNER_CHANGE, body)
}

/// `GET /changes`.
pub fn list_changes(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let wanted_type = optional(query, "change_type");
    let wanted_partnership = optional(query, "partnership_id");
    let changes: Vec<Value> = Records::new(graph, PARTNER_CHANGE)
        .all_or_page(scope, 2000)?
        .into_iter()
        .filter(|row| {
            wanted_type
                .as_deref()
                .map(|want| field(row, "change_type") == want)
                .unwrap_or(true)
                && wanted_partnership
                    .as_deref()
                    .map(|want| field(row, "partnership_id") == want)
                    .unwrap_or(true)
        })
        .collect();
    Ok(json!({"changes": changes, "count": changes.len()}))
}

/// `POST /changes/{change_id}/settle`: no check on the state it is coming from.
pub fn settle_change(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    change_id: &str,
) -> Result<Value, StoreError> {
    let records = Records::new(graph, PARTNER_CHANGE);
    records.get(scope, change_id)?;
    records.update(scope, change_id, &json!({"settlement_status": "settled"}))?;
    records.get(scope, change_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::FakeGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    #[test]
    fn a_retirement_is_owed_capital_current_account_and_goodwill() {
        let graph = FakeGraph::returning(vec![json!({"id": "ch-1"})]);
        let answer = retire(
            &graph,
            &scope(),
            &json!({"partnership_id": "p-1", "partner_id": "1234567890", "partner_name": "Ana",
                    "effective_date": "2026-02-01", "capital_balance": "12000",
                    "current_account_balance": "500", "goodwill_amount": "1500"}),
        )
        .expect("recorded");
        assert_eq!(answer["total_payable"], json!("14000.000000"));
        assert_eq!(answer["change_type"], json!("retirement"));
        assert_eq!(
            answer["journal_entries"][0]["reference"],
            json!("RET-12345678")
        );
        assert_eq!(
            answer["journal_entries"][0]["entries"][3]["credit"],
            json!("14000.000000")
        );
    }

    fn side(draft: &Value, side: &str) -> Money {
        let lines = draft["entries"].as_array().expect("lines");
        let amounts: Vec<Money> = lines
            .iter()
            .map(|line| amount_on(line, side).expect("an amount"))
            .collect();
        Money::sum(&amounts)
    }

    fn retirement(more: Value) -> Result<Value, StoreError> {
        let mut leaver = json!({"partner_name": "Ana", "capital_balance": "12000",
            "current_account_balance": "500", "goodwill_amount": "100"});
        for (key, value) in more.as_object().expect("fields") {
            leaver[key] = value.clone();
        }
        let graph = FakeGraph::returning(vec![json!({"id": "ch-1"})]);
        Ok(retire(&graph, &scope(), &leaver)?["journal_entries"][0].clone())
    }

    #[test]
    fn a_leavers_goodwill_comes_from_the_partners_who_stay() {
        let draft = retirement(json!({"remaining_partners": [
            {"name": "Ben", "share_pct": "2"}, {"name": "Chen", "share_pct": "1"}]}))
        .expect("recorded");
        assert_eq!(draft["entries"][2]["description"], "Partner Capital - Ben");
        assert_eq!(draft["entries"][2]["debit"], "66.670000");
        assert_eq!(draft["entries"][3]["debit"], "33.330000");
        assert_eq!(side(&draft, "debit"), side(&draft, "credit"));

        let unnamed = retirement(json!({})).expect("recorded");
        assert_eq!(unnamed["entries"].as_array().unwrap().len(), 4);
        assert_eq!(side(&unnamed, "debit"), side(&unnamed, "credit"));
    }

    #[test]
    fn an_overdrawn_current_account_is_cleared_on_the_other_side() {
        let draft =
            retirement(json!({"current_account_balance": "-300", "goodwill_amount": "0"})).unwrap();
        assert_eq!(draft["entries"][1]["credit"], "300.000000");
        assert_eq!(draft["entries"][2]["credit"], "11700.000000");
        assert_eq!(side(&draft, "debit"), side(&draft, "credit"));
    }

    #[test]
    fn shares_that_cannot_be_used_are_refused() {
        for partners in [
            json!("Ben"),
            json!([{"name": "Ben"}]),
            json!([{"name": "Ben", "share_pct": "-1"}]),
            json!([{"name": "Ben", "share_pct": "half"}]),
        ] {
            assert!(retirement(json!({"remaining_partners": partners})).is_err());
        }
    }

    #[test]
    fn a_newcomers_goodwill_goes_to_the_partners_already_there() {
        let graph = FakeGraph::returning(vec![json!({"id": "ch-1"})]);
        let answer = admit(
            &graph,
            &scope(),
            &json!({"new_partner_name": "Chen", "goodwill_paid": "100.005",
                "existing_partners": [{"name": "Ana", "share_pct": "50"}, {"name": "Ben", "share_pct": "50"}]}),
        )
        .expect("admitted");
        assert_eq!(answer["change_type"], "admission");
        let draft = &answer["journal_entries"][0];
        assert_eq!(draft["entries"][1]["description"], "Partner Capital - Ana");
        assert_eq!(draft["entries"][1]["account_code"], "3000");
        assert_eq!(draft["entries"][2]["credit"], "50.000000");
        assert_eq!(side(draft, "credit"), Money::parse("100.005").unwrap());
        let owing = json!({"new_partner_name": "Chen", "goodwill_paid": "-1"});
        assert!(admit(&graph, &scope(), &owing).is_err());
    }

    #[test]
    fn a_death_is_owed_the_two_balances_and_names_the_executor() {
        let graph = FakeGraph::returning(vec![json!({"id": "ch-2"})]);
        let answer = record_death(
            &graph,
            &scope(),
            &json!({"partnership_id": "p-1", "partner_id": "p-9", "partner_name": "Bongani",
                    "effective_date": "2026-03-01", "capital_balance": "8000",
                    "current_account_balance": "250", "executor_name": "Chen"}),
        )
        .expect("recorded");
        assert_eq!(answer["total_payable"], json!("8250.000000"));
        assert_eq!(answer["notes"], json!("Payable to executor: Chen"));
    }

    #[test]
    fn an_admission_drafts_the_capital_and_the_goodwill_it_was_paid() {
        let graph = FakeGraph::returning(vec![json!({"id": "ch-3"})]);
        let answer = admit(
            &graph,
            &scope(),
            &json!({"new_partner_id": "abcdef123", "new_partner_name": "Chen",
                    "admission_date": "2026-04-01", "capital_contribution": "4000",
                    "goodwill_paid": "600"}),
        )
        .expect("admitted");
        assert_eq!(answer["journal_entries"].as_array().unwrap().len(), 2);
        assert_eq!(
            answer["journal_entries"][1]["reference"],
            json!("GW-abcdef12")
        );
        assert_eq!(answer["journal_entry_ids"], json!([]));
    }

    #[test]
    fn an_admission_without_a_contribution_drafts_only_what_it_was_paid() {
        let graph = FakeGraph::returning(vec![json!({"id": "ch-4"})]);
        let answer = admit(
            &graph,
            &scope(),
            &json!({"new_partner_id": "abcdef123", "new_partner_name": "Chen",
                    "admission_date": "2026-04-01", "capital_contribution": "0",
                    "goodwill_paid": "600"}),
        )
        .expect("admitted");
        assert_eq!(answer["journal_entries"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn the_listing_filters_by_type_and_by_partnership() {
        let graph = FakeGraph::returning(vec![
            json!({"id": "ch-1", "change_type": "retirement", "partnership_id": "p-1"}),
            json!({"id": "ch-2", "change_type": "death", "partnership_id": "p-1"}),
            json!({"id": "ch-3", "change_type": "death", "partnership_id": "p-2"}),
        ]);
        let answer = list_changes(
            &graph,
            &scope(),
            &json!({"change_type": "death", "partnership_id": "p-1"}),
        )
        .expect("listed");
        assert_eq!(answer["count"], json!(1));
        assert_eq!(answer["changes"][0]["id"], json!("ch-2"));
    }

    #[test]
    fn settling_a_change_the_caller_does_not_hold_is_a_miss() {
        let graph = FakeGraph::returning(vec![]);
        assert!(matches!(
            settle_change(&graph, &scope(), "ch-9"),
            Err(StoreError::NotFound)
        ));
    }
}
