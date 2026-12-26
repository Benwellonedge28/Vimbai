//! The runs a Book holds: opening one, finding it, and listing them.

use serde_json::{json, Value};
use vimbai_common::currencies::decimal_places;
use vimbai_common::hash::sha256_hex;
use vimbai_common::ids::service_id;
use vimbai_store::read::{field, or_default, refused, text};
use vimbai_store::{BookScope, BookTextQuery, Graph, Records, StoreError, PAY_RUN};

use super::{input_snapshot, totals, worker_results};

/// How many runs of one month are read. A month with more is refused rather than half checked.
const RUNS_PER_MONTH: usize = 1000;

/// `POST /pay-runs`: open a run and work it out.
///
/// The reference is the person's own name for the run and there is one run per reference in a Book. The run's id is made
/// from it, so the same request sent twice finds the first run instead of opening a second.
pub fn open(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    currency: &str,
    payload: &Value,
    now: f64,
) -> Result<Value, StoreError> {
    let period = input_snapshot::period_of(payload)?;
    let reference = text(payload, "reference").trim().to_string();
    if reference.is_empty() {
        return Err(refused("Give the run a reference of your own."));
    }
    let run_type = or_default(payload, "run_type", "regular");
    if !["regular", "supplementary"].contains(&run_type.as_str()) {
        return Err(refused("A run is regular or supplementary."));
    }
    let mut run = figures(currency, payload)?;
    run["reference"] = json!(reference);
    nobody_is_paid_twice(graph, scope, &period, &run_type, "", &run)?;
    let id = format!(
        "payrun-{}",
        &sha256_hex(format!("{}\n{reference}", scope.book_id).as_bytes())[..32]
    );
    for (key, value) in [
        ("id", json!(id)),
        ("period", json!(period)),
        ("run_type", json!(run_type)),
        ("status", json!("draft")),
        ("revision", json!(service_id())),
        ("opened_by", json!(scope.user_id)),
        ("opened_at", json!(now)),
    ] {
        run[key] = value;
    }
    let runs = Records::new(graph, PAY_RUN);
    match runs.create(scope, &run) {
        Ok(_) => runs.get(scope, &id),
        Err(error) => match runs.get(scope, &id) {
            Ok(held) if same_statement(&held, &run) => Ok(held),
            Ok(_) => Err(StoreError::Conflict(format!(
                "There is already a pay run called {reference}. Change that one, or use another reference."
            ))),
            Err(_) => Err(error),
        },
    }
}

fn same_statement(held: &Value, asked: &Value) -> bool {
    ["period", "run_type", "currency", "stated"]
        .iter()
        .all(|key| held[*key] == asked[*key])
}

/// Everything worked out from a statement.
pub(super) fn figures(currency: &str, payload: &Value) -> Result<Value, StoreError> {
    let places = decimal_places(currency);
    let people = input_snapshot::people(payload, places)?
        .iter()
        .map(|person| worker_results::work_out(person, places))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({
        "currency": currency,
        "stated": input_snapshot::kept(payload),
        "people": people.iter().map(worker_results::WorkerResult::answer).collect::<Vec<_>>(),
        "people_count": people.len(),
        "totals": totals::of(&people),
    }))
}

/// A person has one regular run a month. A second payment for the same month is a supplementary run, which says so.
pub(super) fn nobody_is_paid_twice(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    period: &str,
    run_type: &str,
    except: &str,
    run: &Value,
) -> Result<(), StoreError> {
    if run_type != "regular" {
        return Ok(());
    }
    for other in of_month(graph, scope, period)? {
        if field(&other, "id") == except
            || field(&other, "run_type") != "regular"
            || field(&other, "status") == "cancelled"
            // the same reference is the same run, which opening answers for itself
            || (except.is_empty() && field(&other, "reference") == field(run, "reference"))
        {
            continue;
        }
        let there = people_of(&other);
        if let Some(twice) = people_of(run).iter().find(|person| {
            there
                .iter()
                .any(|one| one["person_id"] == person["person_id"])
        }) {
            return Err(StoreError::Conflict(format!(
                "{} is already on {} for {period}. Pay them there, or make this a supplementary run.",
                field(twice, "name"),
                field(&other, "reference"),
            )));
        }
    }
    Ok(())
}

fn people_of(run: &Value) -> &[Value] {
    run["people"].as_array().map_or(&[], Vec::as_slice)
}

fn of_month(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    period: &str,
) -> Result<Vec<Value>, StoreError> {
    let runs = Records::new(graph, PAY_RUN).list_by_text(
        scope,
        BookTextQuery {
            equals: Some(("period", period)),
            missing: None,
            order_by: "reference",
            descending: false,
            after_id: None,
            limit: RUNS_PER_MONTH + 1,
        },
    )?;
    if runs.len() > RUNS_PER_MONTH {
        return Err(refused(&format!(
            "{period} has more than {RUNS_PER_MONTH} pay runs, which is more than can be checked."
        )));
    }
    Ok(runs)
}

/// `GET /pay-runs/{id}`: one run with its payslips.
pub fn run(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
) -> Result<Value, StoreError> {
    Records::new(graph, PAY_RUN).get(scope, id)
}

/// `GET /pay-runs?period=2026-11`: the runs of a month, by reference.
///
/// A list answers with totals and no names or pay: who earns what is only in the run itself.
pub fn runs(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let mut held = of_month(graph, scope, &input_snapshot::period_of(query)?)?;
    for run in &mut held {
        if let Some(fields) = run.as_object_mut() {
            fields.remove("people");
            fields.remove("stated");
        }
    }
    Ok(Value::Array(held))
}
