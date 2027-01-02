#![forbid(unsafe_code)]
//! accounting-standards-service, on the store.
//!
//! The standards catalogue itself is code-defined data, not records: fourteen standards and their
//! requirements, lifted unchanged from the service's own definitions into
//! `assets/accounting-standards.json` so nothing in the catalogue is retyped by hand. What a caller
//! owns lives on the store and is Book-scoped: an organization's standard configuration, its account
//! mappings, its accounting policies, and its compliance check history.
//!
//! Nothing here moves money, so there are no amounts to keep exact.
//!
//! The shapes, as shipped, each pinned by a test:
//!
//! * configuring an organization replaces its configuration rather than adding a second one, and a
//!   policy is replaced per organization, standard and policy area;
//! * activating a standard the organization already has changes nothing, and deactivating one it does
//!   not have changes nothing either; both answer as if they had;
//! * a standard's requirements are answered as an empty list for a standard the catalogue does not
//!   describe, while asking for the standard itself refuses;
//! * a compliance check writes one check per requirement of the standard. A requirement the caller gave
//!   no evidence for is not assessed; one it did is the person's attestation, with the status they
//!   stated. Every run is kept under its own id beside the earlier ones (changed 2027-01-02: the check
//!   used to pass whatever was not stated and delete the history);
//! * the counts in a compliance answer are taken from the checks just written: pass, fail, warning, not
//!   applicable and not assessed, each counted apart.

pub mod applicability;
pub mod compliance;
pub mod effective_dates;
pub mod framework;
pub mod frameworks;
pub mod interpretation;
pub mod jurisdiction;
#[path = "standards/module-requirements.rs"]
pub mod module_requirements;
pub mod registry;
pub mod transitions;
pub mod validation;
pub mod versioning;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::{json, Value};
use vimbai_store::read::{field, optional, or_default, refused, text};
use vimbai_store::{
    created_record, BookScope, Graph, Records, StoreError, ACCOUNTING_POLICY, ACCOUNT_MAPPING,
    COMPLIANCE_CHECK, STANDARDS_CONFIG,
};

/// The catalogue as the service defines it: standards and their requirements.
const CATALOGUE: &str = include_str!("../assets/accounting-standards.json");

fn catalogue() -> &'static Value {
    static PARSED: OnceLock<Value> = OnceLock::new();
    PARSED.get_or_init(|| serde_json::from_str(CATALOGUE).expect("the standards catalogue parses"))
}

fn standards() -> &'static Vec<Value> {
    static STANDARDS: OnceLock<Vec<Value>> = OnceLock::new();
    STANDARDS.get_or_init(|| {
        catalogue()
            .get("standards")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    })
}

fn requirements() -> &'static Value {
    static REQUIRED: OnceLock<Value> = OnceLock::new();
    REQUIRED.get_or_init(|| {
        catalogue()
            .get("requirements")
            .cloned()
            .unwrap_or_else(|| json!({}))
    })
}

/// The catalogue's own key for a standard: the value its type is spelled with.
fn standard_of(value: &str) -> Option<&'static Value> {
    standards()
        .iter()
        .find(|standard| standard.get("standard_type").and_then(Value::as_str) == Some(value))
}

fn standard_matching(value: &str) -> Option<&'static Value> {
    standard_of(value).or_else(|| {
        standards()
            .iter()
            .find(|standard| standard.get("key").and_then(Value::as_str) == Some(value))
    })
}

/// A lookup the catalogue, the store or the caller's own records do not satisfy.
/// A record the caller does not hold. Named for what it is: this is a miss, not a refusal, and a miss never
/// admits that something exists elsewhere.
fn missing() -> StoreError {
    StoreError::NotFound
}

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

fn requirement_rows(standard: &str) -> Vec<Value> {
    requirements()
        .get(standard)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

// --- the catalogue ---

/// `/standards`, optionally narrowed by region or type.
pub fn list_standards(query: &Value) -> Value {
    let region = optional(query, "region").map(|value| value.to_lowercase());
    let kind = optional(query, "standard_type");
    let rows: Vec<Value> = standards()
        .iter()
        .filter(|standard| {
            region
                .as_deref()
                .map(|want| field(standard, "region").to_lowercase() == want)
                .unwrap_or(true)
                && kind
                    .as_deref()
                    .map(|want| field(standard, "standard_type") == want)
                    .unwrap_or(true)
        })
        .cloned()
        .collect();
    Value::Array(rows)
}

/// `/standards/{type}`.
pub fn get_standard(standard_type: &str) -> Result<Value, StoreError> {
    standard_matching(standard_type)
        .cloned()
        .ok_or_else(missing)
}

/// `/standards/comparison`.
pub fn compare_standards(first: &str, second: &str) -> Result<Value, StoreError> {
    let one = get_standard(first)?;
    let two = get_standard(second)?;
    let principles = |standard: &Value| -> Vec<String> {
        standard
            .get("key_principles")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    let one_principles = principles(&one);
    let two_principles = principles(&two);

    Ok(json!({
        "standard_1": one,
        "standard_2": two,
        "comparison": {
            "measurement_basis_differences":
                field(&one, "measurement_basis") != field(&two, "measurement_basis"),
            "consolidation_method_differences":
                field(&one, "consolidation_method") != field(&two, "consolidation_method"),
            "key_principles_common": one_principles
                .iter()
                .filter(|principle| two_principles.contains(principle))
                .cloned()
                .collect::<Vec<_>>(),
            "unique_to_standard_1": one_principles
                .iter()
                .filter(|principle| !two_principles.contains(principle))
                .cloned()
                .collect::<Vec<_>>(),
            "unique_to_standard_2": two_principles
                .iter()
                .filter(|principle| !one_principles.contains(principle))
                .cloned()
                .collect::<Vec<_>>(),
        },
    }))
}

/// `/standards/categories`: the standards grouped by region.
pub fn standard_categories() -> Value {
    let mut categories = serde_json::Map::new();
    for standard in standards() {
        let region = field(standard, "region").to_string();
        let entry = categories
            .entry(region)
            .or_insert_with(|| Value::Array(Vec::new()));
        if let Some(items) = entry.as_array_mut() {
            items.push(json!({
                "code": field(standard, "standard_type"),
                "name": field(standard, "name"),
                "country": field(standard, "country"),
            }));
        }
    }
    Value::Object(categories)
}

/// `/standards/{type}/requirements`.
pub fn standard_requirements(standard_type: &str) -> Value {
    Value::Array(requirement_rows(standard_type))
}

/// `/standards/{type}/disclosure-requirements`.
pub fn disclosure_requirements(standard_type: &str) -> Value {
    let rows: Vec<Value> = requirement_rows(standard_type)
        .into_iter()
        .filter(|requirement| requirement.get("disclosure_required") == Some(&json!(true)))
        .map(|requirement| {
            json!({
                "code": field(&requirement, "requirement_code"),
                "description": field(&requirement, "description"),
                "category": field(&requirement, "category"),
                "is_mandatory": requirement.get("is_mandatory").cloned().unwrap_or(Value::Null),
                "disclosure_required": true,
            })
        })
        .collect();
    Value::Array(rows)
}

/// `/standards/{type}/measurement-guide`.
pub fn measurement_guide(standard_type: &str) -> Result<Value, StoreError> {
    let standard = get_standard(standard_type)?;
    let basis = field(&standard, "measurement_basis").to_string();
    let guidance = match field(&standard, "standard_type") {
        "ifrs" => json!({
            "fair_value": "Use market participant assumptions, prioritize observable inputs",
            "historical_cost": "Rarely used except for some assets under IFRS 9",
            "present_value": "Discount using market rate for similar instruments",
        }),
        "us_gaap" => json!({
            "historical_cost": "Primary measurement basis, fair value option available",
            "fair_value": "Used for financial instruments, asset impairments, business combinations",
            "present_value": "Used for leases, asset retirement obligations, environmental liabilities",
        }),
        _ => json!({"default": format!("Measurement basis: {basis}")}),
    };
    Ok(json!({
        "standard": field(&standard, "standard_type"),
        "measurement_basis": basis,
        "guidance": guidance,
    }))
}

// --- an organization's configuration ---

fn config_body(
    organization_id: &str,
    payload: &Value,
    currency: &str,
    created_at: &str,
    updated_at: &str,
) -> Value {
    json!({
        "organization_id": organization_id,
        "primary_standard": or_default(payload, "primary_standard", "ifrs"),
        "selected_standards": strings(payload, "selected_standards"),
        "fiscal_year_end": text(payload, "fiscal_year_end"),
        "reporting_currency": currency,
        "consolidation_required": payload
            .get("consolidation_required")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        "created_at": created_at,
        "updated_at": updated_at,
    })
}

fn configuration_of<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
) -> Result<Option<Value>, StoreError> {
    Ok(Records::new(graph, STANDARDS_CONFIG)
        .all_or_page(scope, 1000)?
        .into_iter()
        .find(|row| field(row, "organization_id") == organization_id))
}

fn replace_configuration<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let records = Records::new(graph, STANDARDS_CONFIG);
    let existing = configuration_of(graph, scope, organization_id)?;
    let created_at = existing
        .as_ref()
        .map(|row| field(row, "created_at").to_string())
        .unwrap_or_else(|| text(payload, "created_at"));
    // Until 2026-12-27 settings sent without a currency turned the Book into a dollar Book, and any word was taken as a currency
    let currency = match text(payload, "reporting_currency").trim() {
        "" => reporting_currency(graph, scope)?,
        stated => stated.to_uppercase(),
    };
    // a change is written down with its rate before the setting changes, so that what was recorded keeps its own money
    crate::foreign_currency::functional_currency::record_change(graph, scope, &currency, payload)?;
    let body = config_body(
        organization_id,
        payload,
        &currency,
        &created_at,
        &text(payload, "updated_at"),
    );
    if let Some(existing) = existing {
        records.delete(scope, field(&existing, "id"))?;
    }
    Ok(written(body.clone(), &records.create(scope, &body)?))
}

/// `POST /organizations/{id}/configuration`: replaces the caller's configuration.
pub fn configure_organization<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    replace_configuration(graph, scope, organization_id, payload)
}

/// `GET /organizations/{id}/configuration`.
pub fn get_configuration<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
) -> Result<Value, StoreError> {
    configuration_of(graph, scope, organization_id)?.ok_or_else(missing)
}

/// `PUT /organizations/{id}/configuration`, which needs one to exist first.
pub fn update_configuration<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    if configuration_of(graph, scope, organization_id)?.is_none() {
        return Err(missing());
    }
    replace_configuration(graph, scope, organization_id, payload)
}

fn toggle_standard<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    standard_type: &str,
    activate: bool,
    stamp: &str,
) -> Result<Value, StoreError> {
    let existing = configuration_of(graph, scope, organization_id)?.ok_or_else(missing)?;
    let mut selected = strings(&existing, "selected_standards");
    let present = selected.iter().any(|value| value == standard_type);
    // a standard already active, or already absent, is left exactly as it is
    if activate && !present {
        selected.push(standard_type.to_string());
    } else if !activate && present {
        selected.retain(|value| value != standard_type);
    } else {
        return Ok(json!({
            "status": if activate { "activated" } else { "deactivated" },
            "standard": standard_type,
        }));
    }

    // The stored row comes back stamped with the scope it was written under. Re-writing it as it stands hands the
    // store's own create() the two keys it refuses - scope comes from the caller, not the payload - so activating a
    // standard answered 422 instead of toggling it. The id stays, so it is still the one configuration record.
    let mut body = existing.clone();
    body["selected_standards"] = json!(selected);
    body["updated_at"] = json!(stamp);
    if let Some(object) = body.as_object_mut() {
        object.remove("user_id");
        object.remove("book_id");
    }
    let records = Records::new(graph, STANDARDS_CONFIG);
    records.delete(scope, field(&existing, "id"))?;
    records.create(scope, &body)?;

    Ok(json!({
        "status": if activate { "activated" } else { "deactivated" },
        "standard": standard_type,
    }))
}

/// `POST /organizations/{id}/standards/{type}/activate`.
pub fn activate_standard<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    standard_type: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    toggle_standard(
        graph,
        scope,
        organization_id,
        standard_type,
        true,
        &text(payload, "updated_at"),
    )
}

/// `POST /organizations/{id}/standards/{type}/deactivate`.
pub fn deactivate_standard<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    standard_type: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    toggle_standard(
        graph,
        scope,
        organization_id,
        standard_type,
        false,
        &text(payload, "updated_at"),
    )
}

// --- account mappings ---

/// `/standards/{type}/account-mapping` listing.
pub fn account_mappings<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    standard_type: &str,
) -> Result<Value, StoreError> {
    let rows: Vec<Value> = Records::new(graph, ACCOUNT_MAPPING)
        .all_or_page(scope, 1000)?
        .into_iter()
        .filter(|row| field(row, "standard_type") == standard_type)
        .collect();
    Ok(Value::Array(rows))
}

/// `POST /standards/{type}/account-mapping`: the path decides the standard.
pub fn add_account_mapping<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    standard_type: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let body = json!({
        "standard_type": standard_type,
        "account_code": text(payload, "account_code"),
        "account_name": text(payload, "account_name"),
        "account_category": or_default(payload, "account_category", "asset"),
        "mapped_to": text(payload, "mapped_to"),
        "notes": text(payload, "notes"),
        "created_at": text(payload, "created_at"),
    });
    let mapping = written(
        body.clone(),
        &Records::new(graph, ACCOUNT_MAPPING).create(scope, &body)?,
    );
    Ok(json!({"status": "added", "mapping": mapping}))
}

// --- policies ---

/// The edition number of a stored policy; rows kept from before editions were numbered are the first edition.
fn edition_of(row: &Value) -> u64 {
    row.get("version").and_then(Value::as_u64).unwrap_or(1)
}

fn same_policy(row: &Value, organization_id: &str, standard_type: &str, policy_area: &str) -> bool {
    field(row, "organization_id") == organization_id
        && field(row, "standard_type") == standard_type
        && field(row, "policy_area") == policy_area
}

/// `POST /organizations/{id}/policies`: a new edition of the policy for one organization, standard and area.
///
/// Earlier editions are kept as they were, so a report approved under one can still be read the way it was approved.
pub fn create_policy<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let standard_type = or_default(payload, "standard_type", "ifrs");
    let policy_area = text(payload, "policy_area");
    let records = Records::new(graph, ACCOUNTING_POLICY);
    let previous = records
        .all_or_page(scope, 1000)?
        .iter()
        .filter(|row| same_policy(row, organization_id, &standard_type, &policy_area))
        .map(edition_of)
        .max();
    let mut body = json!({
        "organization_id": organization_id,
        "standard_type": standard_type,
        "policy_area": policy_area,
        "policy_title": text(payload, "policy_title"),
        "policy_description": text(payload, "policy_description"),
        "measurement_base": text(payload, "measurement_base"),
        "disclosure_level": text(payload, "disclosure_level"),
        "custom_guidance": text(payload, "custom_guidance"),
        "approved_by": text(payload, "approved_by"),
        "effective_date": text(payload, "effective_date"),
        "created_at": text(payload, "created_at"),
        "version": previous.map_or(1, |edition| edition + 1),
    });
    if let Some(edition) = previous {
        body["supersedes_version"] = json!(edition);
    }
    Ok(written(body.clone(), &records.create(scope, &body)?))
}

/// The newest edition of each policy, one per standard and area.
fn newest(rows: Vec<Value>) -> Vec<Value> {
    let mut kept: BTreeMap<(String, String), Value> = BTreeMap::new();
    for row in rows {
        let key = (
            field(&row, "standard_type").to_owned(),
            field(&row, "policy_area").to_owned(),
        );
        let newer = kept
            .get(&key)
            .is_none_or(|held| edition_of(&row) > edition_of(held));
        if newer {
            kept.insert(key, row);
        }
    }
    kept.into_values().collect()
}

/// `/organizations/{id}/policies` listing: the newest edition of each policy, as before editions were kept.
pub fn list_policies<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    let standard = optional(query, "standard_type");
    let rows: Vec<Value> = Records::new(graph, ACCOUNTING_POLICY)
        .all_or_page(scope, 1000)?
        .into_iter()
        .filter(|row| {
            field(row, "organization_id") == organization_id
                && standard
                    .as_deref()
                    .map(|want| field(row, "standard_type") == want)
                    .unwrap_or(true)
        })
        .collect();
    Ok(Value::Array(newest(rows)))
}

/// Whether an edition was in force on a date: one with no effective date applies from the start.
fn in_force_on(row: &Value, as_of: &str) -> bool {
    let from = field(row, "effective_date");
    from.is_empty() || from <= as_of
}

/// `/organizations/{id}/policies/{area}`: one area for one standard, the newest edition, or the one in force on `as_of`.
pub fn policy_for_area<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    policy_area: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    let standard = text(query, "standard_type");
    let as_of = optional(query, "as_of");
    Records::new(graph, ACCOUNTING_POLICY)
        .all_or_page(scope, 1000)?
        .into_iter()
        .filter(|row| same_policy(row, organization_id, &standard, policy_area))
        .filter(|row| as_of.as_deref().is_none_or(|date| in_force_on(row, date)))
        .max_by_key(edition_of)
        .ok_or_else(missing)
}

/// Every edition of one policy, oldest first.
pub fn policy_editions<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    policy_area: &str,
    standard_type: &str,
) -> Result<Value, StoreError> {
    let mut rows: Vec<Value> = Records::new(graph, ACCOUNTING_POLICY)
        .all_or_page(scope, 1000)?
        .into_iter()
        .filter(|row| same_policy(row, organization_id, standard_type, policy_area))
        .collect();
    rows.sort_by_key(edition_of);
    Ok(Value::Array(rows))
}

/// The edition of every policy area in force on a date, for a report to pin.
pub(crate) fn policies_in_force<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    standard_type: &str,
    as_of: &str,
) -> Result<Vec<Value>, StoreError> {
    let rows: Vec<Value> = Records::new(graph, ACCOUNTING_POLICY)
        .all_or_page(scope, 1000)?
        .into_iter()
        .filter(|row| {
            field(row, "organization_id") == organization_id
                && field(row, "standard_type") == standard_type
        })
        .filter(|row| in_force_on(row, as_of))
        .collect();
    Ok(newest(rows))
}

// --- compliance ---

/// `POST /organizations/{id}/compliance/check`: one check per requirement, replacing the history.
pub fn run_compliance_check<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let standard_type = or_default(payload, "standard_type", "ifrs");
    let validations = payload
        .get("validation_results")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let check_date = text(payload, "check_date");
    // every run is kept: it is evidence of what was known on that day, and a later run does not rewrite it
    let run_id = vimbai_common::ids::service_id();

    let mut checks = Vec::new();
    for requirement in requirement_rows(&standard_type) {
        let code = field(&requirement, "requirement_code").to_string();
        let mut check = json!({
            "organization_id": organization_id,
            "standard_type": standard_type,
            "check_date": check_date,
            "run_id": run_id,
            // a requirement nobody gave evidence for has not been assessed; it has not passed
            "status": NOT_ASSESSED,
            "evidence": "none",
            "area": field(&requirement, "category"),
            "requirement": code,
            "finding": Value::Null,
            "severity": Value::Null,
            "recommendation": Value::Null,
        });
        if let Some(result) = validations
            .iter()
            .find(|result| field(result, "code") == code)
        {
            check["status"] = json!(stated_status(result)?);
            // what a person states is their attestation, named as theirs; the engine has not verified it
            check["evidence"] = json!("attested");
            check["attested_by"] = json!(scope.user_id);
            check["finding"] = result.get("finding").cloned().unwrap_or(Value::Null);
            check["severity"] = result.get("severity").cloned().unwrap_or(Value::Null);
            check["recommendation"] = result.get("recommendation").cloned().unwrap_or(Value::Null);
        }
        checks.push(check);
    }
    let evidence_digest = vimbai_common::hash::sha256_hex(
        serde_json::to_string(&checks)
            .map_err(|error| StoreError::Graph(error.to_string()))?
            .as_bytes(),
    );

    let records = Records::new(graph, COMPLIANCE_CHECK);
    let mut stored = Vec::new();
    for check in &checks {
        let mut kept = check.clone();
        kept["evidence_digest"] = json!(evidence_digest);
        records.create(scope, &kept)?;
        stored.push(kept);
    }

    let count = |status: &str| {
        stored
            .iter()
            .filter(|check| field(check, "status") == status)
            .count()
    };

    Ok(json!({
        "organization_id": organization_id,
        "standard": standard_type,
        "total_checks": stored.len(),
        "passed": count("pass"),
        "failed": count("fail"),
        "warnings": count("warning"),
        "not_assessed": count(NOT_ASSESSED),
        "not_applicable": count("not_applicable"),
        "run_id": run_id,
        "evidence_digest": evidence_digest,
        "checks": stored,
    }))
}

/// A requirement with no evidence behind it.
const NOT_ASSESSED: &str = "not_assessed";

/// The states a supplied result may state, each its own: passing is not the absence of failing.
const STATUSES: [&str; 5] = ["pass", "fail", "warning", "not_applicable", NOT_ASSESSED];

/// The status a supplied result states, by its `status` or an older client's `passed`, or not assessed when it says
/// neither.
fn stated_status(result: &Value) -> Result<String, StoreError> {
    let said = text(result, "status");
    if !said.trim().is_empty() {
        let said = said.trim().to_string();
        if !STATUSES.contains(&said.as_str()) {
            return Err(refused(&format!(
                "A requirement's status is one of {}; {said} is not.",
                STATUSES.join(", ")
            )));
        }
        return Ok(said);
    }
    Ok(match result.get("passed").and_then(Value::as_bool) {
        Some(true) => "pass".into(),
        Some(false) => "fail".into(),
        None => NOT_ASSESSED.into(),
    })
}

/// `/organizations/{id}/compliance/history`.
pub fn compliance_history<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    organization_id: &str,
) -> Result<Value, StoreError> {
    let rows: Vec<Value> = Records::new(graph, COMPLIANCE_CHECK)
        .all_or_page(scope, 1000)?
        .into_iter()
        .filter(|row| field(row, "organization_id") == organization_id)
        .collect();
    Ok(Value::Array(rows))
}

/// The money this Book keeps its own books in, as the Book stated it; a Book that never said keeps USD, which is what
/// the shipped settings defaulted to.
pub fn reporting_currency(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<String, StoreError> {
    vimbai_books::configuration::settings::book_currency(graph, scope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::FakeGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    #[test]
    fn the_catalogue_keeps_every_standard_it_shipped() {
        assert_eq!(standards().len(), 14);
        // the keys the service answered by, and the type it files each under
        let ifrs = standard_matching("ifrs").expect("ifrs");
        assert_eq!(field(ifrs, "code"), "IFRS");
        assert_eq!(field(ifrs, "region"), "International");
        assert_eq!(field(ifrs, "measurement_basis"), "fair_value");
        // the UK standard is keyed by its type, but its code is the standard's own name
        let uk = standard_matching("uk_gaap").expect("uk");
        assert_eq!(field(uk, "code"), "FRS 102");
    }

    #[test]
    fn standards_are_listed_and_narrowed() {
        let all = list_standards(&json!({}));
        assert_eq!(all.as_array().expect("standards").len(), 14);
        let asia = list_standards(&json!({"region": "asia"}));
        assert!(asia.as_array().expect("asia").len() >= 3, "{asia}");
        let uk = list_standards(&json!({"standard_type": "uk_gaap"}));
        assert_eq!(uk.as_array().expect("uk").len(), 1);
    }

    #[test]
    fn an_unknown_standard_is_refused_but_its_requirements_are_empty() {
        assert!(get_standard("mars_gaap").is_err());
        assert_eq!(standard_requirements("mars_gaap"), json!([]));
        assert_eq!(disclosure_requirements("mars_gaap"), json!([]));
    }

    #[test]
    fn the_comparison_finds_what_only_one_standard_holds() {
        let answer = compare_standards("ifrs", "us_gaap").expect("compared");
        assert_eq!(
            answer["comparison"]["measurement_basis_differences"],
            json!(true)
        );
        let shared = answer["comparison"]["key_principles_common"]
            .as_array()
            .expect("common");
        assert!(shared.is_empty(), "the two share no wording: {shared:?}");
    }

    #[test]
    fn the_requirements_and_disclosures_come_from_the_catalogue() {
        let all = standard_requirements("ifrs");
        assert_eq!(all.as_array().expect("requirements").len(), 4);
        let disclosed = disclosure_requirements("ifrs");
        assert_eq!(disclosed.as_array().expect("disclosures").len(), 4);
        assert_eq!(disclosed[0]["code"], json!("IFRS_15"));
    }

    #[test]
    fn the_measurement_guide_follows_the_standard() {
        let ifrs = measurement_guide("ifrs").expect("guide");
        assert_eq!(ifrs["measurement_basis"], json!("fair_value"));
        assert!(ifrs["guidance"]["fair_value"].is_string());
        let other = measurement_guide("south_african_gaap").expect("guide");
        assert!(other["guidance"]["default"]
            .as_str()
            .expect("default")
            .starts_with("Measurement basis:"));
    }

    #[test]
    fn configuring_an_organization_replaces_its_configuration() {
        let graph = vimbai_store::fake::MemoryGraph::new();
        let send = |standard: &str| {
            let sent = json!({"primary_standard": standard, "reporting_currency": "USD"});
            configure_organization(&graph, &scope(), "org-1", &sent).expect("configured")
        };
        send("ifrs");
        let answer = send("us_gaap");
        assert_eq!(answer["organization_id"], json!("org-1"));
        // the earlier configuration was removed rather than left beside the new one
        let held = Records::new(&graph, STANDARDS_CONFIG)
            .every(&scope())
            .expect("the configurations");
        assert_eq!(held.len(), 1);
        assert_eq!(held[0]["primary_standard"], json!("us_gaap"));
        assert_eq!(held[0]["id"], answer["id"]);
    }

    #[test]
    fn activating_a_standard_the_organization_already_has_changes_nothing() {
        let graph = FakeGraph::returning(vec![json!({
            "id": "c-1", "organization_id": "org-1", "selected_standards": ["ifrs"]
        })]);
        let answer =
            activate_standard(&graph, &scope(), "org-1", "ifrs", &json!({})).expect("activated");
        assert_eq!(answer["status"], json!("activated"));
        // nothing was written: the only statement was the read
        assert_eq!(graph.statements(), 1);
    }

    #[test]
    fn activating_a_new_standard_stores_it_beside_the_others() {
        let graph = FakeGraph::queue(vec![
            vec![json!({"id": "c-1", "organization_id": "org-1",
                        "selected_standards": ["ifrs"]})],
            vec![json!({"id": "c-1"})],
            vec![json!({"id": "c-2"})],
        ]);
        activate_standard(
            &graph,
            &scope(),
            "org-1",
            "us_gaap",
            &json!({"updated_at": "now"}),
        )
        .expect("activated");
        let (_, params) = graph.statement(2);
        assert_eq!(
            params["props"]["selected_standards"],
            json!(["ifrs", "us_gaap"])
        );
    }

    #[test]
    fn a_requirement_nobody_gave_evidence_for_is_not_assessed() {
        let graph = vimbai_store::fake::MemoryGraph::new();
        let answer = run_compliance_check(
            &graph,
            &scope(),
            "org-1",
            &json!({"standard_type": "ifrs",
            "validation_results": [
                {"code": "IFRS_16", "status": "fail", "severity": "high"},
                {"code": "IFRS_13", "status": "warning"}
            ]}),
        )
        .expect("checked");
        assert_eq!(answer["total_checks"], json!(4));
        assert_eq!(answer["passed"], json!(0));
        assert_eq!(answer["failed"], json!(1));
        assert_eq!(answer["warnings"], json!(1));
        assert_eq!(answer["not_assessed"], json!(2));
        let failed = answer["checks"]
            .as_array()
            .expect("checks")
            .iter()
            .find(|check| check["requirement"] == json!("IFRS_16"))
            .cloned()
            .expect("ifrs 16");
        assert_eq!(failed["status"], json!("fail"));
        assert_eq!(failed["area"], json!("Leases"));
        assert_eq!(failed["evidence"], json!("attested"));
    }

    #[test]
    fn a_second_check_keeps_the_first_in_the_history() {
        let graph = vimbai_store::fake::MemoryGraph::new();
        run_compliance_check(&graph, &scope(), "org-1", &json!({"standard_type": "ifrs"}))
            .expect("first");
        run_compliance_check(&graph, &scope(), "org-1", &json!({"standard_type": "ifrs"}))
            .expect("second");
        let history = compliance_history(&graph, &scope(), "org-1").expect("history");
        assert_eq!(history.as_array().map(Vec::len), Some(8), "{history}");
    }

    #[test]
    fn a_standard_with_no_requirements_records_no_checks() {
        let graph = vimbai_store::fake::MemoryGraph::new();
        let answer = run_compliance_check(
            &graph,
            &scope(),
            "org-1",
            &json!({"standard_type": "us_gaap"}),
        )
        .expect("checked");
        assert_eq!(answer["total_checks"], json!(2));
        assert_eq!(answer["passed"], json!(0));
        assert_eq!(answer["not_assessed"], json!(2));
    }

    #[test]
    fn a_new_policy_is_a_new_edition_and_the_old_one_stays() {
        let graph = vimbai_store::fake::MemoryGraph::new();
        let write = |title: &str, from: &str| {
            create_policy(
                &graph,
                &scope(),
                "org-1",
                &json!({"standard_type": "ifrs", "policy_area": "revenue", "policy_title": title, "effective_date": from}),
            )
            .expect("policy")
        };
        assert_eq!(write("Five step model", "2026-01-01")["version"], json!(1));
        let second = write("Five step model, revised", "2027-01-01");
        assert_eq!(
            (
                second["version"].clone(),
                second["supersedes_version"].clone()
            ),
            (json!(2), json!(1))
        );
        let editions =
            policy_editions(&graph, &scope(), "org-1", "revenue", "ifrs").expect("editions");
        assert_eq!(editions.as_array().map(Vec::len), Some(2));
        let listed = list_policies(&graph, &scope(), "org-1", &json!({})).expect("listed");
        assert_eq!(listed[0]["version"], json!(2));
        let then = policy_for_area(
            &graph,
            &scope(),
            "org-1",
            "revenue",
            &json!({"standard_type": "ifrs", "as_of": "2026-06-30"}),
        )
        .expect("in force then");
        assert_eq!(then["version"], json!(1));
    }

    #[test]
    fn an_account_mapping_takes_its_standard_from_the_path() {
        let graph = FakeGraph::returning(vec![json!({"id": "m-1"})]);
        let answer = add_account_mapping(
            &graph,
            &scope(),
            "us_gaap",
            &json!({"account_code": "4000", "account_name": "Revenue",
                    "account_category": "revenue"}),
        )
        .expect("mapping");
        assert_eq!(answer["status"], json!("added"));
        assert_eq!(answer["mapping"]["standard_type"], json!("us_gaap"));
        let (_, params) = graph.statement(0);
        assert_eq!(params["props"]["standard_type"], json!("us_gaap"));
    }

    #[test]
    fn a_policy_for_an_area_that_was_never_written_is_refused() {
        let graph = FakeGraph::returning(vec![json!({
            "id": "p-1", "organization_id": "org-1", "standard_type": "ifrs",
            "policy_area": "leases"
        })]);
        assert!(policy_for_area(
            &graph,
            &scope(),
            "org-1",
            "revenue",
            &json!({"standard_type": "ifrs"})
        )
        .is_err());
    }

    #[test]
    fn settings_sent_without_a_currency_keep_the_books_own() {
        let graph = vimbai_store::fake::MemoryGraph::new();
        let scope = BookScope::new("user-1", "book-1");
        let send = |sent: Value| configure_organization(&graph, &scope, "org-1", &sent);
        send(json!({"reporting_currency": "kwd"})).expect("a dinar Book");
        let after = send(json!({"fiscal_year_end": "12-31"})).expect("a change");
        assert_eq!(after["reporting_currency"], json!("KWD"));
        assert!(send(json!({"reporting_currency": "money"})).is_err());
        assert_eq!(reporting_currency(&graph, &scope).expect("read"), "KWD");
    }
}
