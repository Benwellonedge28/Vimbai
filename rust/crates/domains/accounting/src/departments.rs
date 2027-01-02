#![forbid(unsafe_code)]
//! departmental-accounting-service, on the store.
//!
//! Departments and their cost structure: allocation rules, cost pools, the allocation run that
//! spreads a pool across departments, inter-department billing and its approval, the department
//! financial summary and performance report, and the comparison and cost-distribution reports.
//!
//! Amounts are exact. A percentage is worked out from the amounts and answered as text with two places, and is null when there
//! is nothing to measure it by.
//!
//! * a pool is shared over the active departments it does not exclude, by its basis: `headcount`, `revenue`, `expenses`, or
//!   `equal` parts. The shares add up to the pool to the last cent. When the figure of one department is not known, or all of
//!   them are zero, nothing is shared: the pool stays open, and the whole amount is answered as `unallocated`,
//! * a pool's `included_departments` is kept and not consulted,
//! * running a pool again replaces the earlier results,
//! * a budget variance is the budget less what was spent, so a negative one is overspending,
//! * a figure nobody gave is null and is named in `missing_figures`. It is not a figure of nothing,
//! * the performance report's cost efficiency reads "Good" below a cost ratio of eighty percent, and its budget adherence is
//!   judged on the variance percentage against five,
//! * approving a bill returns the journal entry it implies rather than posting it.
//!
//! Revenue, direct expenses and budget totals come with the question (`revenue`, `direct_expenses`, `budget_total`). A report
//! on several departments takes them by department id: `revenue_by_department` and so on.

use serde_json::{json, Value};
use vimbai_common::dates::{on_or_after, on_or_before};
use vimbai_common::figures::{percent, text_or_null};
use vimbai_common::Money;

use vimbai_store::amounts::{amount, wire};
use vimbai_store::read::{field, optional, or_default, refused, text};
use vimbai_store::{
    created_record, BookScope, Graph, Records, StoreError, DEPARTMENT, DEPARTMENT_ALLOCATION,
    DEPARTMENT_ALLOCATION_RULE, DEPARTMENT_COST_POOL, DEPARTMENT_FINANCIALS, INTER_DEPARTMENT_BILL,
};

fn flag(payload: &Value, key: &str) -> Option<bool> {
    payload.get(key).and_then(Value::as_bool)
}

/// A list of ids, whether it arrives as an array or as one comma-separated query value.
fn strings(payload: &Value, key: &str) -> Vec<String> {
    match payload.get(key) {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        Some(Value::String(text)) => text
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

/// An amount if there is one. A blank is none; one that cannot be read is refused.
fn known(record: &Value, key: &str) -> Result<Option<Money>, StoreError> {
    match record.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(given)) if given.trim().is_empty() => Ok(None),
        Some(_) => amount(record, key).map(Some),
    }
}

/// The figure of one department: from `{key}_by_department`, or else from `{key}` when the question is about that one alone.
fn figure_of(query: &Value, key: &str, id: &str, alone: bool) -> Result<Option<Money>, StoreError> {
    match query.get(format!("{key}_by_department")) {
        Some(by_department @ Value::Object(_)) => known(by_department, id),
        _ if alone => known(query, key),
        _ => Ok(None),
    }
}

fn wired(amount: Option<&Money>) -> Value {
    amount.map_or(Value::Null, wire)
}

/// `part` as a percentage of `whole`, when both are known and there is a whole.
fn share_of(part: Option<&Money>, whole: Option<&Money>) -> Option<Money> {
    percent(part?, whole?)
}

fn stored(record: &Value, key: &str) -> Result<Money, StoreError> {
    vimbai_store::amounts::stored_amount(record, key)
}

fn written(body: Value, saved: &Value) -> Value {
    let mut answer = created_record(saved);
    match (answer.as_object_mut(), body.as_object()) {
        (Some(answer), Some(fields)) => {
            for (key, value) in fields {
                answer.entry(key.clone()).or_insert_with(|| value.clone());
            }
            Value::Object(answer.clone())
        }
        _ => body,
    }
}

fn rows_of<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    kind: vimbai_store::RecordKind,
) -> Result<Vec<Value>, StoreError> {
    Records::new(graph, kind).list(scope, 1000)
}

// --- departments ---

/// How many people a department has, or null when nobody said.
fn headcount(payload: &Value) -> Result<Value, StoreError> {
    let Some(count) = known(payload, "headcount")? else {
        return Ok(Value::Null);
    };
    if count.is_negative() || count != count.truncate() {
        return Err(refused("headcount must be a whole number of people"));
    }
    Ok(json!(count.to_fixed(0)))
}

/// `/departments`: the department, plus the cost centre it needs.
pub fn create_department<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let name = text(payload, "department_name");
    let code = text(payload, "department_code");
    let body = json!({
        "department_code": code,
        "department_name": name,
        "department_type": or_default(payload, "department_type", "cost"),
        "parent_department_id": text(payload, "parent_department_id"),
        "manager_id": text(payload, "manager_id"),
        "manager_name": text(payload, "manager_name"),
        "cost_center_code": text(payload, "cost_center_code"),
        "revenue_center_code": text(payload, "revenue_center_code"),
        "status": or_default(payload, "status", "active"),
        "budget_id": text(payload, "budget_id"),
        "account_code": text(payload, "account_code"),
        "headcount": headcount(payload)?,
        "created_at": text(payload, "created_at"),
        "updated_at": text(payload, "created_at"),
    });
    let department = written(
        body.clone(),
        &Records::new(graph, DEPARTMENT).create(scope, &body)?,
    );
    Ok(json!({
        "department": department,
        "cost_centre": json!({
            "account_number": format!("DEPT-{code}"),
            "account_name": format!("{name} - Cost Center"),
            "account_type": "Expense",
            "description": format!("Cost center for {name}"),
        }),
    }))
}

/// `/departments` listing.
pub fn list_departments<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let kind = optional(query, "department_type");
    let status = optional(query, "status");
    let parent = optional(query, "parent_id");
    let rows: Vec<Value> = rows_of(graph, scope, DEPARTMENT)?
        .into_iter()
        .filter(|row| {
            kind.as_deref()
                .map(|want| field(row, "department_type") == want)
                .unwrap_or(true)
                && status
                    .as_deref()
                    .map(|want| field(row, "status") == want)
                    .unwrap_or(true)
                && parent
                    .as_deref()
                    .map(|want| field(row, "parent_department_id") == want)
                    .unwrap_or(true)
        })
        .collect();
    Ok(Value::Array(rows))
}

/// `/departments/{id}`.
pub fn get_department<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    department_id: &str,
) -> Result<Value, StoreError> {
    Records::new(graph, DEPARTMENT).get(scope, department_id)
}

/// `/departments/{id}` update: a full replace, as shipped.
pub fn update_department<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    department_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let records = Records::new(graph, DEPARTMENT);
    records.get(scope, department_id)?;
    // only what was sent changes, and the department keeps its id: what was allocated to it is held under that id
    let mut changes = serde_json::Map::new();
    for key in [
        "department_code",
        "department_name",
        "department_type",
        "parent_department_id",
        "manager_id",
        "manager_name",
        "cost_center_code",
        "revenue_center_code",
        "status",
        "budget_id",
        "account_code",
        "updated_at",
    ] {
        if payload.get(key).is_some_and(Value::is_string) {
            changes.insert(key.to_owned(), json!(text(payload, key)));
        }
    }
    for needed in [
        "department_code",
        "department_name",
        "department_type",
        "status",
    ] {
        if changes.get(needed) == Some(&json!("")) {
            changes.remove(needed);
        }
    }
    if payload.get("headcount").is_some() {
        changes.insert("headcount".to_owned(), headcount(payload)?);
    }
    records.update(scope, department_id, &Value::Object(changes))
}

/// `/departments/{id}/hierarchy`: the department, its parents above it and its children.
pub fn department_hierarchy<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    department_id: &str,
) -> Result<Value, StoreError> {
    let department = Records::new(graph, DEPARTMENT).get(scope, department_id)?;
    let all = rows_of(graph, scope, DEPARTMENT)?;

    let mut parents = Vec::new();
    let mut current = field(&department, "parent_department_id").to_string();
    // walk up, stopping if the chain loops back on itself or reaches a department that is gone
    while !current.is_empty() && parents.len() < all.len() {
        match all.iter().find(|row| field(row, "id") == current) {
            Some(row) => {
                parents.push(row.clone());
                current = field(row, "parent_department_id").to_string();
            }
            None => break,
        }
    }
    let children: Vec<Value> = all
        .into_iter()
        .filter(|row| field(row, "parent_department_id") == department_id)
        .collect();

    Ok(json!({
        "department": department,
        "parents": parents,
        "children": children,
    }))
}

// --- allocation rules ---

/// `/allocation-rules`.
pub fn create_allocation_rule<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let body = json!({
        "department_id": text(payload, "department_id"),
        "cost_type": text(payload, "cost_type"),
        "allocation_basis": or_default(payload, "allocation_basis", "headcount"),
        "allocation_method": or_default(payload, "allocation_method", "direct"),
        "percentage": text_or_null(known(payload, "percentage")?.as_ref(), 2),
        "custom_formula": text(payload, "custom_formula"),
        "priority": payload.get("priority").and_then(Value::as_i64).unwrap_or(1),
        "is_active": flag(payload, "is_active").unwrap_or(true),
        "created_at": text(payload, "created_at"),
    });
    Ok(written(
        body.clone(),
        &Records::new(graph, DEPARTMENT_ALLOCATION_RULE).create(scope, &body)?,
    ))
}

/// `/allocation-rules` listing.
pub fn list_allocation_rules<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let department = optional(query, "department_id");
    let rows: Vec<Value> = rows_of(graph, scope, DEPARTMENT_ALLOCATION_RULE)?
        .into_iter()
        .filter(|row| {
            department
                .as_deref()
                .map(|want| field(row, "department_id") == want)
                .unwrap_or(true)
        })
        .collect();
    Ok(Value::Array(rows))
}

/// `DELETE /allocation-rules/{id}`: the rule is deactivated, not removed.
pub fn deactivate_allocation_rule<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    rule_id: &str,
) -> Result<Value, StoreError> {
    Records::new(graph, DEPARTMENT_ALLOCATION_RULE).update(
        scope,
        rule_id,
        &json!({"is_active": false}),
    )?;
    Ok(json!({"status": "deactivated", "rule_id": rule_id}))
}

// --- cost pools ---

/// `/cost-pools`.
pub fn create_cost_pool<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let total = amount(payload, "total_amount")?;
    let body = json!({
        "pool_name": text(payload, "pool_name"),
        "pool_type": text(payload, "pool_type"),
        "total_amount": wire(&total),
        "allocation_basis": basis_of(payload)?,
        "allocation_method": or_default(payload, "allocation_method", "direct"),
        "included_departments": strings(payload, "included_departments"),
        "excluded_departments": strings(payload, "excluded_departments"),
        "status": or_default(payload, "status", "open"),
        "period_start": text(payload, "period_start"),
        "period_end": text(payload, "period_end"),
        "created_at": text(payload, "created_at"),
    });
    Ok(written(
        body.clone(),
        &Records::new(graph, DEPARTMENT_COST_POOL).create(scope, &body)?,
    ))
}

/// `/cost-pools` listing.
pub fn list_cost_pools<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let status = optional(query, "status");
    let rows: Vec<Value> = rows_of(graph, scope, DEPARTMENT_COST_POOL)?
        .into_iter()
        .filter(|row| {
            status
                .as_deref()
                .map(|want| field(row, "status") == want)
                .unwrap_or(true)
        })
        .collect();
    Ok(Value::Array(rows))
}

/// `/cost-pools/{id}`.
pub fn get_cost_pool<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    pool_id: &str,
) -> Result<Value, StoreError> {
    Records::new(graph, DEPARTMENT_COST_POOL).get(scope, pool_id)
}

// --- the allocation run ---

/// What a pool is shared by. Equal parts when nobody said.
fn basis_of(record: &Value) -> Result<String, StoreError> {
    let basis = or_default(record, "allocation_basis", "equal");
    match basis.as_str() {
        "equal" | "headcount" | "revenue" | "expenses" => Ok(basis),
        // a pool saved with this word has always been shared in equal parts
        "direct" => Ok("equal".to_owned()),
        _ => Err(refused(&format!(
            "A pool is shared by headcount, revenue, expenses or in equal parts, not by \"{basis}\"."
        ))),
    }
}

/// The figure each department is measured by, and the names of those whose figure is not known.
fn drivers(
    basis: &str,
    departments: &[Value],
    payload: &Value,
) -> Result<(Vec<Money>, Vec<String>), StoreError> {
    let mut weights = Vec::new();
    let mut missing = Vec::new();
    for department in departments {
        let weight = match basis {
            "equal" => Some(Money::from_i64(1)),
            "headcount" => match figure_of(payload, basis, field(department, "id"), false)? {
                None => known(department, "headcount")?,
                given => given,
            },
            _ => figure_of(payload, basis, field(department, "id"), false)?,
        };
        let name = field(department, "department_name");
        match weight {
            Some(weight) if weight.is_negative() => {
                return Err(refused(&format!(
                    "The {basis} of {name} is below zero, so a cost cannot be shared by it."
                )))
            }
            Some(weight) => weights.push(weight),
            None => missing.push(format!("{name}: {basis}")),
        }
    }
    Ok((weights, missing))
}

/// `/allocate`: spreads the pool across the departments and keeps the result, replacing the last run.
///
/// Nothing is shared on a guess. When a department's figure is missing, or all of them are nothing, the pool stays as it was and
/// the whole of it is answered as unallocated.
pub fn run_allocation<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let pool_id = text(payload, "cost_pool_id");
    let pools = Records::new(graph, DEPARTMENT_COST_POOL);
    let pool = pools.get(scope, &pool_id)?;
    let total_pool = stored(&pool, "total_amount")?;
    let basis = basis_of(&pool)?;
    let method = or_default(&pool, "allocation_method", "direct");
    let excluded = strings(&pool, "excluded_departments");

    // every active department the pool does not exclude, whatever it says is included
    let mut departments: Vec<Value> = Records::new(graph, DEPARTMENT)
        .every_newest_first(scope)?
        .into_iter()
        .filter(|row| {
            field(row, "status") == "active" && !excluded.iter().any(|id| id == field(row, "id"))
        })
        .collect();
    // by id, so that a department which is renamed keeps the odd cent it had
    departments.sort_by(|one, two| field(one, "id").cmp(field(two, "id")));

    let (weights, missing) = drivers(&basis, &departments, payload)?;
    let measured = Money::sum(&weights);
    if !missing.is_empty() || measured.is_zero() {
        return Ok(json!({
            "cost_pool": pool,
            "allocations": [],
            "total_allocated": wire(&Money::zero()),
            "unallocated": wire(&total_pool),
            "missing_figures": missing,
            "journal_entries": [],
        }));
    }

    let results = Records::new(graph, DEPARTMENT_ALLOCATION);
    let earlier: Vec<Value> = results
        .every_newest_first(scope)?
        .into_iter()
        .filter(|row| field(row, "cost_pool_id") == pool_id)
        .collect();

    let period_start = text(payload, "period_start");
    let period_end = text(payload, "period_end");
    let mut allocations = Vec::new();
    let mut journals = Vec::new();
    let mut total_allocated = Money::zero();
    let short_id: String = pool_id.chars().take(8).collect();
    for ((department, weight), allocated) in departments
        .iter()
        .zip(&weights)
        .zip(total_pool.allocate(&weights, 2))
    {
        total_allocated = total_allocated.plus(&allocated);
        let body = json!({
            "department_id": field(department, "id"),
            "department_name": field(department, "department_name"),
            "cost_pool_id": pool_id,
            "cost_pool_name": field(&pool, "pool_name"),
            "allocated_amount": wire(&allocated),
            "allocation_percentage": text_or_null(percent(weight, &measured).as_ref(), 2),
            "allocation_basis_used": basis,
            "calculation_details": {
                "basis": basis,
                "method": method,
                "driver": weight.to_string(),
                "total_pool": wire(&total_pool),
            },
            "period_start": period_start,
            "period_end": period_end,
            "created_at": text(payload, "created_at"),
        });
        let saved = results.create(scope, &body)?;
        allocations.push(written(body, &saved));

        let code = field(department, "department_code");
        journals.push(json!({
            "description": format!(
                "Cost allocation from {} to {}",
                field(&pool, "pool_name"),
                field(department, "department_name"),
            ),
            "reference": format!("ALLOC-{short_id}"),
            "date": text(payload, "date"),
            "lines": [
                json!({"account_code": format!("DEPT-{code}"),
                       "description": format!("Allocated cost from {}", field(&pool, "pool_name")),
                       "debit": true, "amount": wire(&allocated)}),
                json!({"account_code": format!("POOL-{short_id}"),
                       "description": format!("Cost pool {}", field(&pool, "pool_name")),
                       "debit": false, "amount": wire(&allocated)}),
            ],
        }));
    }

    // the results of the run before this one, which were read before anything new was written
    for row in earlier {
        results.delete(scope, field(&row, "id"))?;
    }
    let unallocated = total_pool.minus(&total_allocated);
    let closed = pools.update(
        scope,
        &pool_id,
        &json!({"period_start": period_start, "period_end": period_end, "status": "closed"}),
    )?;

    Ok(json!({
        "cost_pool": written(pool, &closed),
        "allocations": allocations,
        "total_allocated": wire(&total_allocated),
        "unallocated": wire(&unallocated),
        "missing_figures": [],
        "journal_entries": journals,
    }))
}

/// `/allocations/{pool_id}`.
pub fn allocation_results<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    pool_id: &str,
) -> Result<Value, StoreError> {
    let rows: Vec<Value> = Records::new(graph, DEPARTMENT_ALLOCATION)
        .every_newest_first(scope)?
        .into_iter()
        .filter(|row| field(row, "cost_pool_id") == pool_id)
        .collect();
    Ok(Value::Array(rows))
}

// --- inter-department billing ---

/// `/inter-department-bills`.
pub fn create_inter_department_bill<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let total = amount(payload, "amount")?;
    let body = json!({
        "bill_number": text(payload, "bill_number"),
        "from_department_id": text(payload, "from_department_id"),
        "from_department_name": text(payload, "from_department_name"),
        "to_department_id": text(payload, "to_department_id"),
        "to_department_name": text(payload, "to_department_name"),
        "service_description": text(payload, "service_description"),
        "service_category": text(payload, "service_category"),
        "amount": wire(&total),
        "billing_date": text(payload, "billing_date"),
        "period_start": text(payload, "period_start"),
        "period_end": text(payload, "period_end"),
        "status": or_default(payload, "status", "pending"),
        "approved_by": text(payload, "approved_by"),
        "invoice_id": text(payload, "invoice_id"),
        "notes": text(payload, "notes"),
        "created_at": text(payload, "created_at"),
    });
    Ok(written(
        body.clone(),
        &Records::new(graph, INTER_DEPARTMENT_BILL).create(scope, &body)?,
    ))
}

/// `/inter-department-bills` listing.
pub fn list_inter_department_bills<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let from = optional(query, "from_dept_id");
    let to = optional(query, "to_dept_id");
    let status = optional(query, "status");
    let rows: Vec<Value> = rows_of(graph, scope, INTER_DEPARTMENT_BILL)?
        .into_iter()
        .filter(|row| {
            from.as_deref()
                .map(|want| field(row, "from_department_id") == want)
                .unwrap_or(true)
                && to
                    .as_deref()
                    .map(|want| field(row, "to_department_id") == want)
                    .unwrap_or(true)
                && status
                    .as_deref()
                    .map(|want| field(row, "status") == want)
                    .unwrap_or(true)
        })
        .collect();
    Ok(Value::Array(rows))
}

/// `/inter-department-bills/{id}/approve`, plus the entry the approval implies.
pub fn approve_inter_department_bill<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    bill_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let bills = Records::new(graph, INTER_DEPARTMENT_BILL);
    let existing = bills.get(scope, bill_id)?;
    let approved_by = text(payload, "approved_by");
    let bill = written(
        existing.clone(),
        &bills.update(
            scope,
            bill_id,
            &json!({"status": "approved", "approved_by": approved_by}),
        )?,
    );

    let departments = rows_of(graph, scope, DEPARTMENT)?;
    let find = |id: &str| {
        departments
            .iter()
            .find(|row| field(row, "id") == id)
            .cloned()
    };
    let from_department = find(field(&existing, "from_department_id"));
    let to_department = find(field(&existing, "to_department_id"));
    let amount = stored(&existing, "amount")?;

    let entry = match (from_department, to_department) {
        (Some(from), Some(to)) => {
            let from_code = match optional(&from, "cost_center_code") {
                Some(code) => code,
                None => format!("DEPT-{}", field(&from, "department_code")),
            };
            let to_code = match optional(&to, "revenue_center_code") {
                Some(code) => code,
                None => format!("DEPT-{}", field(&to, "department_code")),
            };
            json!({
                "description": format!(
                    "Inter-dept billing: {} -> {}",
                    field(&from, "department_name"),
                    field(&to, "department_name"),
                ),
                "reference": field(&existing, "bill_number"),
                "date": field(&existing, "billing_date"),
                "lines": [
                    json!({"account_code": from_code,
                           "description": format!("Charge to {}", field(&to, "department_name")),
                           "debit": true, "amount": wire(&amount)}),
                    json!({"account_code": to_code,
                           "description": format!("Service provided to {}", field(&from, "department_name")),
                           "debit": false, "amount": wire(&amount)}),
                ],
            })
        }
        _ => Value::Null,
    };

    Ok(json!({"bill": bill, "journal_entry": entry}))
}

// --- the department financial summary ---

struct Figures {
    revenue: Option<Money>,
    direct_expenses: Option<Money>,
    allocated_costs: Money,
    budget_total: Option<Money>,
}

impl Figures {
    fn total_expenses(&self) -> Option<Money> {
        self.direct_expenses
            .as_ref()
            .map(|direct| direct.plus(&self.allocated_costs))
    }

    fn net_income(&self) -> Option<Money> {
        Some(self.revenue.as_ref()?.minus(&self.total_expenses()?))
    }

    /// The figures this summary needed and nobody gave.
    fn missing(&self, department: &Value) -> Vec<String> {
        [
            ("revenue", self.revenue.is_none()),
            ("direct_expenses", self.direct_expenses.is_none()),
        ]
        .into_iter()
        .filter(|(_, missing)| *missing)
        .map(|(name, _)| format!("{}: {name}", field(department, "department_name")))
        .collect()
    }
}

/// Whether a result belongs in the period that was asked about. One saved without a period always does, as it always has.
fn in_period(row: &Value, query: &Value) -> bool {
    let within = |key: &str, check: fn(&str, &str) -> bool| {
        let (held, asked) = (field(row, key), field(query, key));
        held.is_empty() || asked.is_empty() || check(held, asked)
    };
    within("period_start", on_or_after) && within("period_end", on_or_before)
}

fn allocated_in<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Vec<Value>, StoreError> {
    Ok(Records::new(graph, DEPARTMENT_ALLOCATION)
        .every_newest_first(scope)?
        .into_iter()
        .filter(|row| in_period(row, query))
        .collect())
}

fn figures(
    allocated: &[Value],
    department_id: &str,
    query: &Value,
    alone: bool,
) -> Result<Figures, StoreError> {
    let mut costs = Money::zero();
    for row in allocated {
        if field(row, "department_id") == department_id {
            costs = costs.plus(&stored(row, "allocated_amount")?);
        }
    }
    let given = |key: &str| figure_of(query, key, department_id, alone);
    Ok(Figures {
        revenue: given("revenue")?,
        direct_expenses: given("direct_expenses")?,
        allocated_costs: costs,
        budget_total: given("budget_total")?,
    })
}

fn period_label(query: &Value) -> String {
    let start = text(query, "period_start");
    let end = text(query, "period_end");
    let day = |value: &str| value.chars().take(10).collect::<String>();
    format!("{} to {}", day(&start), day(&end))
}

fn summary(department: &Value, period: &str, calculated: &Figures) -> Result<Value, StoreError> {
    let total_expenses = calculated.total_expenses();
    let variance = match (&calculated.budget_total, &total_expenses) {
        (Some(budget), Some(spent)) => Some(budget.minus(spent)),
        _ => None,
    };
    let people = known(department, "headcount")?.filter(|people| !people.is_zero());
    let per_head = |amount: Option<&Money>| {
        wired(
            amount
                .zip(people.as_ref())
                .map(|(amount, people)| amount.over(people).round(2))
                .as_ref(),
        )
    };

    Ok(json!({
        "department_id": field(department, "id"),
        "department_name": field(department, "department_name"),
        "period": period,
        "revenue": wired(calculated.revenue.as_ref()),
        "direct_expenses": wired(calculated.direct_expenses.as_ref()),
        "allocated_costs": wire(&calculated.allocated_costs),
        "total_expenses": wired(total_expenses.as_ref()),
        "net_income": wired(calculated.net_income().as_ref()),
        "budget_variance": wired(variance.as_ref()),
        "budget_variance_percentage": text_or_null(
            share_of(variance.as_ref(), calculated.budget_total.as_ref()).as_ref(),
            2,
        ),
        "headcount": department.get("headcount").cloned().unwrap_or(Value::Null),
        "revenue_per_head": per_head(calculated.revenue.as_ref()),
        "cost_per_head": per_head(total_expenses.as_ref()),
        "missing_figures": calculated.missing(department),
    }))
}

/// `/departments/{id}/financials`, cached per department and period start.
pub fn department_financials<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    department_id: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    let department = Records::new(graph, DEPARTMENT).get(scope, department_id)?;
    let calculated = figures(
        &allocated_in(graph, scope, query)?,
        department_id,
        query,
        true,
    )?;
    let period = period_label(query);
    let answer = summary(&department, &period, &calculated)?;

    let cache_key = format!(
        "{department_id}-{}",
        text(query, "period_start")
            .chars()
            .take(10)
            .collect::<String>()
    );
    let cache = Records::new(graph, DEPARTMENT_FINANCIALS);
    for row in cache.all_or_page(scope, 1000)? {
        if field(&row, "cache_key") == cache_key {
            cache.delete(scope, field(&row, "id"))?;
        }
    }
    let mut body = answer.clone();
    body["cache_key"] = json!(cache_key);
    cache.create(scope, &body)?;

    Ok(answer)
}

/// `/departments/{id}/performance-report`.
pub fn performance_report<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    department_id: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    let department = Records::new(graph, DEPARTMENT).get(scope, department_id)?;
    let calculated = figures(
        &allocated_in(graph, scope, query)?,
        department_id,
        query,
        true,
    )?;
    let period = period_label(query);
    let financials = summary(&department, &period, &calculated)?;

    let revenue = calculated.revenue.as_ref();
    let profit_margin = share_of(calculated.net_income().as_ref(), revenue);
    let cost_ratio = share_of(calculated.total_expenses().as_ref(), revenue);
    let variance_pct = share_of(
        known(&financials, "budget_variance")?.as_ref(),
        calculated.budget_total.as_ref(),
    );

    let mut recommendations = Vec::new();
    if profit_margin
        .as_ref()
        .is_some_and(|margin| *margin < Money::from_i64(10))
    {
        recommendations.push(json!(
            "Consider increasing prices or reducing costs to improve profit margin"
        ));
    }
    if cost_ratio
        .as_ref()
        .is_some_and(|ratio| *ratio > Money::from_i64(90))
    {
        recommendations.push(json!(
            "Review expense allocations and identify cost reduction opportunities"
        ));
    }
    // allocated costs against half the direct expenses, compared exactly rather than at 0.5
    if calculated
        .direct_expenses
        .as_ref()
        .is_some_and(|direct| calculated.allocated_costs.times(&Money::from_i64(2)) > *direct)
    {
        recommendations.push(json!(
            "High allocated costs relative to direct expenses - review allocation methods"
        ));
    }

    Ok(json!({
        "department_id": department_id,
        "department_name": field(&department, "department_name"),
        "period_start": text(query, "period_start"),
        "period_end": text(query, "period_end"),
        "financial_summary": financials,
        "kpis": {
            "profit_margin": text_or_null(profit_margin.as_ref(), 2),
            "cost_ratio": text_or_null(cost_ratio.as_ref(), 2),
            "cost_efficiency": cost_ratio.as_ref().map(|ratio| {
                if *ratio < Money::from_i64(80) { "Good" } else { "Needs Improvement" }
            }),
            "budget_adherence": variance_pct.as_ref().map(|variance| {
                if variance.abs() < Money::from_i64(5) { "On Budget" } else { "Over/Under Budget" }
            }),
        },
        "comparisons": {"budget_execution": Value::Null},
        "recommendations": recommendations,
        "generated_at": text(query, "generated_at"),
    }))
}

// --- reports ---

/// The comparison behind both `/reports/department-comparison` shapes.
pub fn compare_departments<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let ids = strings(query, "department_ids");
    let period = period_label(query);

    let allocated = allocated_in(graph, scope, query)?;
    let mut comparisons = Vec::new();
    let mut missing = Vec::new();
    let (mut total_revenue, mut total_expenses, mut total_net) = (
        Some(Money::zero()),
        Some(Money::zero()),
        Some(Money::zero()),
    );
    for id in &ids {
        let department = Records::new(graph, DEPARTMENT).get(scope, id)?;
        let calculated = figures(&allocated, id, query, ids.len() == 1)?;
        let net = calculated.net_income();
        total_revenue = added(total_revenue, calculated.revenue.as_ref());
        total_expenses = added(total_expenses, calculated.total_expenses().as_ref());
        total_net = added(total_net, net.as_ref());
        missing.extend(calculated.missing(&department));
        comparisons.push((net, summary(&department, &period, &calculated)?));
    }
    // the best result first; one that is not known comes last
    comparisons.sort_by(|(one, _), (two, _)| two.cmp(one));
    let comparisons: Vec<Value> = comparisons.into_iter().map(|(_, row)| row).collect();

    Ok(json!({
        "period": period,
        "departments": comparisons,
        "summary": {
            "total_revenue": wired(total_revenue.as_ref()),
            "total_expenses": wired(total_expenses.as_ref()),
            "total_net_income": wired(total_net.as_ref()),
        },
        "missing_figures": missing,
    }))
}

/// A total is known only while every part of it is.
fn added(total: Option<Money>, part: Option<&Money>) -> Option<Money> {
    Some(total?.plus(part?))
}

/// `/reports/cost-distribution`.
pub fn cost_distribution<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let period = period_label(query);
    let allocated = allocated_in(graph, scope, query)?;
    let departments: Vec<Value> = rows_of(graph, scope, DEPARTMENT)?
        .into_iter()
        .filter(|department| field(department, "status") == "active")
        .collect();
    let mut costs = Vec::new();
    let mut missing = Vec::new();
    let mut total = Some(Money::zero());
    for department in &departments {
        let calculated = figures(
            &allocated,
            field(department, "id"),
            query,
            departments.len() == 1,
        )?;
        if calculated.direct_expenses.is_none() {
            missing.push(format!(
                "{}: direct_expenses",
                field(department, "department_name")
            ));
        }
        total = added(total, calculated.total_expenses().as_ref());
        costs.push(calculated);
    }
    let rows: Vec<Value> = departments
        .iter()
        .zip(&costs)
        .map(|(department, calculated)| {
            let spent = calculated.total_expenses();
            json!({
                "department_id": field(department, "id"),
                "department_name": field(department, "department_name"),
                "department_type": field(department, "department_type"),
                "direct_costs": wired(calculated.direct_expenses.as_ref()),
                "allocated_costs": wire(&calculated.allocated_costs),
                "total_costs": wired(spent.as_ref()),
                "percentage_of_total": text_or_null(
                    share_of(spent.as_ref(), total.as_ref()).as_ref(),
                    2,
                ),
            })
        })
        .collect();

    Ok(json!({
        "period": period,
        "distribution": rows,
        "total_cost_pool": wired(total.as_ref()),
        "missing_figures": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::{FakeGraph, MemoryGraph};

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    #[test]
    fn a_new_department_comes_with_its_cost_centre() {
        let graph = FakeGraph::returning(vec![json!({"id": "d-1"})]);
        let answer = create_department(
            &graph,
            &scope(),
            &json!({"department_code": "OPS", "department_name": "Operations",
                    "manager_id": "u-1", "manager_name": "Ana"}),
        )
        .expect("created");
        assert_eq!(answer["department"]["department_name"], json!("Operations"));
        assert_eq!(answer["cost_centre"]["account_number"], json!("DEPT-OPS"));
    }

    #[test]
    fn the_hierarchy_walks_up_and_lists_the_children() {
        let graph = FakeGraph::queue(vec![
            vec![json!({"id": "d-2", "department_name": "Ops", "parent_department_id": "d-1"})],
            vec![
                json!({"id": "d-1", "department_name": "Group", "parent_department_id": ""}),
                json!({"id": "d-2", "department_name": "Ops", "parent_department_id": "d-1"}),
                json!({"id": "d-3", "department_name": "Desk", "parent_department_id": "d-2"}),
            ],
        ]);
        let answer = department_hierarchy(&graph, &scope(), "d-2").expect("hierarchy");
        assert_eq!(answer["parents"].as_array().expect("parents").len(), 1);
        assert_eq!(answer["parents"][0]["department_name"], json!("Group"));
        assert_eq!(answer["children"][0]["department_name"], json!("Desk"));
    }

    #[test]
    fn a_bill_approval_returns_the_entry_with_its_account_codes() {
        let graph = FakeGraph::queue(vec![
            vec![
                json!({"id": "b-1", "bill_number": "B-1", "amount": "250.75",
                        "from_department_id": "d-1", "to_department_id": "d-2",
                        "billing_date": "2026-03-01T00:00:00Z"}),
            ],
            vec![json!({"id": "b-1"})],
            vec![
                json!({"id": "d-1", "department_code": "OPS", "department_name": "Ops",
                       "cost_center_code": "CC-OPS", "revenue_center_code": ""}),
                json!({"id": "d-2", "department_code": "SAL", "department_name": "Sales",
                       "cost_center_code": "", "revenue_center_code": ""}),
            ],
        ]);
        let answer =
            approve_inter_department_bill(&graph, &scope(), "b-1", &json!({"approved_by": "ana"}))
                .expect("approved");
        let lines = answer["journal_entry"]["lines"].as_array().expect("lines");
        assert_eq!(lines[0]["account_code"], json!("CC-OPS"));
        // the receiving side has no revenue centre, so it falls back to its department code
        assert_eq!(lines[1]["account_code"], json!("DEPT-SAL"));
        assert_eq!(lines[0]["amount"], json!("250.750000"));
    }

    /// Three departments, one of them closed, and a pool to share.
    fn group(pool: Value) -> (MemoryGraph, String, Vec<String>) {
        let graph = MemoryGraph::new();
        let ids = [
            ("Ops", "active", "6"),
            ("Sales", "active", "3"),
            ("Old", "closed", "9"),
        ]
        .into_iter()
        .map(|(name, status, people)| {
            let made = create_department(
                &graph,
                &scope(),
                &json!({"department_code": name, "department_name": name, "status": status,
                        "headcount": people}),
            )
            .expect("a department");
            field(&made["department"], "id").to_owned()
        })
        .collect();
        let pool = create_cost_pool(&graph, &scope(), &pool).expect("a pool");
        let pool_id = field(&pool, "id").to_owned();
        (graph, pool_id, ids)
    }

    /// What each department was given, by name.
    fn shares(answer: &Value) -> Vec<(String, String)> {
        let mut shares: Vec<_> = answer["allocations"]
            .as_array()
            .expect("allocations")
            .iter()
            .map(|row| (text(row, "department_name"), text(row, "allocated_amount")))
            .collect();
        shares.sort();
        shares
    }

    fn pairs(given: [(&str, &str); 2]) -> Vec<(String, String)> {
        given
            .map(|(name, amount)| (name.to_owned(), amount.to_owned()))
            .to_vec()
    }

    #[test]
    fn a_pool_is_shared_by_headcount_to_the_last_cent() {
        let (graph, pool, _) = group(
            json!({"pool_name": "Rent", "total_amount": "100.00", "allocation_basis": "headcount"}),
        );
        let answer = run_allocation(&graph, &scope(), &json!({"cost_pool_id": pool})).expect("run");
        assert_eq!(
            shares(&answer),
            pairs([("Ops", "66.670000"), ("Sales", "33.330000")])
        );
        assert_eq!(answer["total_allocated"], json!("100.000000"));
        assert_eq!(answer["unallocated"], json!("0.000000"));
        assert_eq!(answer["cost_pool"]["status"], json!("closed"));
        assert_eq!(
            answer["journal_entries"].as_array().expect("entries").len(),
            2
        );
    }

    #[test]
    fn a_pool_nobody_gave_a_basis_is_shared_in_equal_parts() {
        let (graph, pool, _) = group(json!({"pool_name": "Rent", "total_amount": "0.05"}));
        let answer = run_allocation(&graph, &scope(), &json!({"cost_pool_id": pool})).expect("run");
        assert_eq!(answer["total_allocated"], json!("0.050000"));
        assert_eq!(
            answer["allocations"][0]["allocation_percentage"],
            json!("50.00")
        );
    }

    #[test]
    fn a_pool_is_shared_by_the_revenue_or_the_expenses_it_is_given() {
        for basis in ["revenue", "expenses"] {
            let (graph, pool, ids) = group(
                json!({"pool_name": "Adverts", "total_amount": "300", "allocation_basis": basis}),
            );
            let mut asked = json!({"cost_pool_id": pool});
            asked[format!("{basis}_by_department")] =
                json!({ids[0].as_str(): "100", ids[1].as_str(): "200"});
            let answer = run_allocation(&graph, &scope(), &asked).expect("run");
            assert_eq!(
                shares(&answer),
                pairs([("Ops", "100.000000"), ("Sales", "200.000000")]),
                "{basis}"
            );
        }
    }

    #[test]
    fn nothing_is_shared_while_a_figure_is_missing_or_all_are_nothing() {
        let (graph, pool, ids) = group(
            json!({"pool_name": "Adverts", "total_amount": "300", "allocation_basis": "revenue"}),
        );
        let run = |revenue: Value| {
            run_allocation(
                &graph,
                &scope(),
                &json!({"cost_pool_id": pool, "revenue_by_department": revenue}),
            )
        };
        let missing = run(json!({ids[0].as_str(): "100"})).expect("an answer");
        assert_eq!(missing["missing_figures"], json!(["Sales: revenue"]));
        assert_eq!(missing["unallocated"], json!("300.000000"));
        assert_eq!(missing["allocations"], json!([]));

        let nothing = run(json!({ids[0].as_str(): "0", ids[1].as_str(): "0"})).expect("an answer");
        assert_eq!(nothing["unallocated"], json!("300.000000"));
        // the pool is still there to be shared
        let held = get_cost_pool(&graph, &scope(), &pool).expect("the pool");
        assert_eq!(field(&held, "status"), "open");
        assert!(run(json!({ids[0].as_str(): "-1", ids[1].as_str(): "5"})).is_err());
    }

    #[test]
    fn a_run_is_kept_and_the_next_one_takes_its_place() {
        let (graph, pool, _) = group(
            json!({"pool_name": "Rent", "total_amount": "90", "allocation_basis": "headcount"}),
        );
        for _ in 0..2 {
            run_allocation(&graph, &scope(), &json!({"cost_pool_id": pool})).expect("run");
            let held = allocation_results(&graph, &scope(), &pool).expect("results");
            assert_eq!(
                shares(&json!({"allocations": held})),
                pairs([("Ops", "60.000000"), ("Sales", "30.000000")])
            );
        }
    }

    #[test]
    fn an_excluded_department_takes_no_part_and_an_unknown_basis_is_refused() {
        let (graph, _, ids) = group(json!({"pool_name": "Rent", "total_amount": "90"}));
        let pool = create_cost_pool(
            &graph,
            &scope(),
            &json!({"pool_name": "Cars", "total_amount": "80", "excluded_departments": [ids[1]]}),
        )
        .expect("a pool");
        let answer = run_allocation(
            &graph,
            &scope(),
            &json!({"cost_pool_id": field(&pool, "id")}),
        )
        .expect("run");
        assert_eq!(
            shares(&answer),
            vec![("Ops".to_owned(), "80.000000".to_owned())]
        );
        assert!(create_cost_pool(
            &graph,
            &scope(),
            &json!({"pool_name": "Luck", "total_amount": "1", "allocation_basis": "stars"}),
        )
        .is_err());
    }

    #[test]
    fn a_renamed_department_keeps_its_id_and_what_was_allocated_to_it() {
        let (graph, pool, ids) = group(
            json!({"pool_name": "Rent", "total_amount": "90", "allocation_basis": "headcount"}),
        );
        run_allocation(&graph, &scope(), &json!({"cost_pool_id": pool})).expect("run");
        let renamed = update_department(
            &graph,
            &scope(),
            &ids[0],
            &json!({"department_name": "Operations"}),
        )
        .expect("renamed");
        assert_eq!(field(&renamed, "id"), ids[0]);
        assert_eq!(field(&renamed, "department_code"), "Ops");
        let answer = department_financials(
            &graph,
            &scope(),
            &ids[0],
            &json!({"revenue": "1000", "direct_expenses": "240", "budget_total": "400"}),
        )
        .expect("financials");
        assert_eq!(answer["allocated_costs"], json!("60.000000"));
        assert_eq!(answer["total_expenses"], json!("300.000000"));
        assert_eq!(answer["net_income"], json!("700.000000"));
        // the budget less what was spent
        assert_eq!(answer["budget_variance"], json!("100.000000"));
        assert_eq!(answer["budget_variance_percentage"], json!("25.00"));
        assert_eq!(answer["cost_per_head"], json!("50.000000"));
    }

    #[test]
    fn a_department_is_charged_only_for_the_period_that_was_asked_about() {
        let (graph, pool, ids) = group(
            json!({"pool_name": "Rent", "total_amount": "90", "allocation_basis": "headcount"}),
        );
        run_allocation(
            &graph,
            &scope(),
            &json!({"cost_pool_id": pool, "period_start": "2026-03-01", "period_end": "2026-03-31"}),
        )
        .expect("run");
        let costs = |start: &str, end: &str| {
            department_financials(
                &graph,
                &scope(),
                &ids[0],
                &json!({"period_start": start, "period_end": end}),
            )
            .expect("financials")["allocated_costs"]
                .clone()
        };
        assert_eq!(costs("2026-03-01T00:00:00Z", "2026-03-31"), "60.000000");
        assert_eq!(costs("2026-04-01", "2026-04-30"), "0.000000");
    }

    #[test]
    fn figures_nobody_gave_are_named_and_are_not_nothing() {
        let (graph, _, ids) = group(json!({"pool_name": "Rent", "total_amount": "90"}));
        let report =
            performance_report(&graph, &scope(), &ids[0], &json!({"direct_expenses": "50"}))
                .expect("a report");
        assert_eq!(
            report["financial_summary"]["missing_figures"],
            json!(["Ops: revenue"])
        );
        for unknown in [
            "profit_margin",
            "cost_ratio",
            "cost_efficiency",
            "budget_adherence",
        ] {
            assert_eq!(report["kpis"][unknown], Value::Null, "{unknown}");
        }
        assert_eq!(report["financial_summary"]["net_income"], Value::Null);
        assert_eq!(report["recommendations"], json!([]));
    }

    #[test]
    fn the_report_judges_efficiency_on_the_cost_ratio() {
        let (graph, _, ids) = group(json!({"pool_name": "Rent", "total_amount": "90"}));
        let report = performance_report(
            &graph,
            &scope(),
            &ids[0],
            &json!({"revenue": "100", "direct_expenses": "95", "budget_total": "100"}),
        )
        .expect("a report");
        assert_eq!(report["kpis"]["cost_ratio"], json!("95.00"));
        assert_eq!(report["kpis"]["profit_margin"], json!("5.00"));
        assert_eq!(
            report["kpis"]["cost_efficiency"],
            json!("Needs Improvement")
        );
        // five percent under is not "less than five"
        assert_eq!(
            report["kpis"]["budget_adherence"],
            json!("Over/Under Budget")
        );
        assert_eq!(
            report["recommendations"].as_array().expect("advice").len(),
            2
        );
    }

    #[test]
    fn departments_are_compared_each_with_its_own_figures_and_the_best_comes_first() {
        let (graph, _, ids) = group(json!({"pool_name": "Rent", "total_amount": "90"}));
        let asked = json!({
            "department_ids": [ids[0], ids[1]],
            "revenue_by_department": {ids[0].as_str(): "900", ids[1].as_str(): "10000"},
            "direct_expenses_by_department": {ids[0].as_str(): "100", ids[1].as_str(): "50"},
        });
        let answer = compare_departments(&graph, &scope(), &asked).expect("a comparison");
        assert_eq!(answer["departments"][0]["department_name"], json!("Sales"));
        assert_eq!(answer["summary"]["total_revenue"], json!("10900.000000"));
        assert_eq!(answer["summary"]["total_net_income"], json!("10750.000000"));

        // one figure cannot be the figure of two departments
        let unsaid = compare_departments(
            &graph,
            &scope(),
            &json!({"department_ids": [ids[0], ids[1]], "revenue": "900"}),
        )
        .expect("a comparison");
        assert_eq!(unsaid["summary"]["total_revenue"], Value::Null);
        assert_eq!(
            unsaid["missing_figures"].as_array().expect("names").len(),
            4
        );
    }

    #[test]
    fn the_cost_distribution_splits_the_active_departments() {
        let (graph, _, ids) = group(json!({"pool_name": "Rent", "total_amount": "90"}));
        let answer = cost_distribution(
            &graph,
            &scope(),
            &json!({"direct_expenses_by_department": {ids[0].as_str(): "25", ids[1].as_str(): "75"}}),
        )
        .expect("a distribution");
        let rows = answer["distribution"].as_array().expect("rows");
        assert_eq!(rows.len(), 2);
        assert_eq!(answer["total_cost_pool"], json!("100.000000"));
        for row in rows {
            let share = if row["department_name"] == json!("Ops") {
                "25.00"
            } else {
                "75.00"
            };
            assert_eq!(row["percentage_of_total"], json!(share));
        }
        let unsaid = cost_distribution(&graph, &scope(), &json!({})).expect("a distribution");
        assert_eq!(unsaid["total_cost_pool"], Value::Null);
    }
}
