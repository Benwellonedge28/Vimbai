//! The totals of each group on a day.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use vimbai_classification::aggregation::rollup_plan;
use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_common::Money;
use vimbai_store::amounts::wire;
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, StoreError};

use super::tree::{budget, groups_on};

/// Each group with its accounts and the debits and credits of every account in it or in a group under it, as the trial balance has
/// them on the day. An account in no group is listed apart, never put in one. A figure that cannot be read is an error, not a zero.
pub fn totals(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
    today: CivilDate,
) -> Result<Value, StoreError> {
    let written = text(query, "date");
    let day = match written.trim() {
        "" => today,
        one => read_date(one).map_err(|_| {
            refused(&format!(
                "A day reads like 2026-12-28, and {one:?} does not."
            ))
        })?,
    };
    let (edition, groups, placed) = groups_on(graph, scope, day)?;
    let plan = rollup_plan(&edition, &placed, day, &mut budget())
        .map_err(|error| StoreError::Graph(error.to_string()))?;
    let trial =
        crate::ledger_book::trial_balance(graph, scope, &json!({"as_of_date": day.to_string()}))?;
    let mut columns: BTreeMap<String, (Money, Money, Value)> = BTreeMap::new();
    for row in trial["accounts"].as_array().into_iter().flatten() {
        let read = |key: &str| {
            Money::parse(field(row, key)).map_err(|_| {
                StoreError::Graph(format!(
                    "the {key} of account {} cannot be read",
                    field(row, "account_number")
                ))
            })
        };
        columns.insert(
            field(row, "account_number").to_owned(),
            (read("debit")?, read("credit")?, row.clone()),
        );
    }
    let mut answer_groups = Vec::new();
    for group in groups {
        let key = field(&group, "key").to_owned();
        let concept = vimbai_classification::identity::ConceptId::new(&key)
            .map_err(|error| StoreError::Graph(error.to_string()))?;
        let (mut debit, mut credit) = (Money::zero(), Money::zero());
        for subject in plan.members.get(&concept).into_iter().flatten() {
            if let Some((one, other, _)) = columns.get(subject.as_str()) {
                debit = debit.plus(one);
                credit = credit.plus(other);
            }
        }
        let direct: Vec<&str> = plan
            .direct
            .get(&concept)
            .into_iter()
            .flatten()
            .map(|one| one.as_str())
            .collect();
        let mut row = group;
        row["accounts"] = json!(direct);
        row["debit"] = wire(&debit);
        row["credit"] = wire(&credit);
        row["net"] = wire(&debit.minus(&credit));
        answer_groups.push(row);
    }
    answer_groups.sort_by(|one, other| field(one, "code").cmp(field(other, "code")));
    let grouped: Vec<&str> = placed.iter().map(|one| one.subject.as_str()).collect();
    let ungrouped: Vec<Value> = columns
        .iter()
        .filter(|(number, _)| !grouped.contains(&number.as_str()))
        .map(|(number, (_, _, row))| json!({"account_number": number, "account_name": field(row, "account_name"), "debit": row["debit"], "credit": row["credit"]}))
        .collect();
    Ok(json!({
        "date": day.to_string(),
        "groups": answer_groups,
        "ungrouped": ungrouped,
        "is_balanced": trial["is_balanced"],
        "note": if edition.concepts().is_empty() {
            "This Book has no groups yet. Make one, like 1000 Assets, and put accounts in it."
        } else {
            "Each group counts its own accounts and those of the groups under it, each account once."
        },
    }))
}
