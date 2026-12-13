//! Authenticated and natively fenced disclosure for protected ledger routes.

use accounting::ledger_book::SnapshotReport;
use axum::{
    http::{header::CACHE_CONTROL, HeaderMap, HeaderValue},
    response::Response,
    Extension,
};
use security_services::{
    book_security::{export_requirements, lifecycle_requirements, reporting_disclosure},
    context::builder::SecurityContext,
    ledger_security::{account_access, journal_access, reconciliation_access},
    policies::registry::StoredAuthority,
    resource_security::{
        budgets::ByteBudget, input_validation::require_encoded_query,
        memory_requirements::require_json_bytes, pagination::PageBudget,
    },
    verification::{historical_verification, reports, transaction_verification::LedgerPrefix},
};
use serde_json::Value;
use store::{
    protected_ledger_read::LedgerResource,
    protected_reporting::{
        ReportRead, CLOSED_PERIODS, LEDGER_CHECKPOINT_CANDIDATE, LEDGER_INTEGRITY,
        LEDGER_RECOVERY_READINESS, RECONCILIATION_LATEST, RECONCILIATION_LIST,
    },
    read::refused,
    StoreError,
};

use crate::{
    journal_trust::{self, JournalMode, JournalTrust},
    journal_workflow::{trusted_book_disclosure, trusted_recovery_disclosure},
    records::{answer, GraphHandle},
};

#[derive(Clone)]
pub(crate) struct NativeLedgerPage;

pub(crate) fn protected_response(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    resource: LedgerResource,
    target: Option<&str>,
    query: Option<&str>,
) -> Option<Response> {
    let mut response =
        with_protected_context(graph, headers, mode, |context, authority, trust| {
            require_encoded_query(
                query.unwrap_or_default(),
                ByteBudget::new(trust.ledger_report_budget.byte_limit()),
            )?;
            let budget = trust.evaluation_budget;
            match (resource, target) {
                (LedgerResource::Journal, Some(id)) => journal_access::read_entry(
                    graph.as_ref(),
                    context,
                    authority,
                    id,
                    PageBudget::from_request(None, trust.ledger_read_line_limit)?,
                    budget,
                ),
                (LedgerResource::Account, Some(number)) => {
                    account_access::read_account(graph.as_ref(), context, authority, number, budget)
                }
                (resource, None) => {
                    let query = ReadQuery::parse(query, resource)?;
                    let page = PageBudget::from_request(query.limit, trust.ledger_read_page_limit)?;
                    match resource {
                        LedgerResource::Account => account_access::read_accounts(
                            graph.as_ref(),
                            context,
                            authority,
                            query.after.as_deref(),
                            page,
                            budget,
                        ),
                        LedgerResource::Journal => journal_access::read_entries(
                            graph.as_ref(),
                            context,
                            authority,
                            journal_access::JournalPage {
                                after: query.after.as_deref(),
                                start_date: query.start.as_deref(),
                                end_date: query.end.as_deref(),
                                rows: page,
                            },
                            budget,
                        ),
                    }
                }
            }
        })?;
    if target.is_none() {
        response.extensions_mut().insert(NativeLedgerPage);
    }
    Some(response)
}

pub(crate) fn report_response(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    report: SnapshotReport,
    query: Option<&str>,
) -> Option<Response> {
    protected_report(graph, headers, mode, report, None, query)
}

pub(crate) fn account_report_response(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    report: SnapshotReport,
    account: &str,
    query: Option<&str>,
) -> Option<Response> {
    let mut response = protected_report(graph, headers, mode, report, Some(account), query)?;
    response.extensions_mut().insert(NativeLedgerPage);
    Some(response)
}

fn protected_report(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    report: SnapshotReport,
    account: Option<&str>,
    query: Option<&str>,
) -> Option<Response> {
    with_protected_context(graph, headers, mode, |context, authority, trust| {
        require_encoded_query(
            query.unwrap_or_default(),
            ByteBudget::new(trust.ledger_report_budget.byte_limit()),
        )?;
        let parameters = report_parameters(report, account, query, trust.ledger_read_page_limit)?;
        let read = ReportRead {
            operation: report.operation(),
            parameters: &parameters,
            budget: trust.ledger_report_budget,
        };
        let inputs = reporting_disclosure::load(
            graph.as_ref(),
            context,
            authority,
            read,
            trust.evaluation_budget,
            trust.ledger_report_work_limit,
        )?;
        let result = report.calculate(
            inputs.accounts(),
            inputs.journals(),
            inputs.cash_accounts(),
            &parameters,
        )?;
        require_json_bytes(&result, read.budget.byte_limit())?;
        Ok(result)
    })
}

fn report_parameters(
    report: SnapshotReport,
    account: Option<&str>,
    query: Option<&str>,
    page_limit: std::num::NonZeroUsize,
) -> Result<Value, StoreError> {
    let allowed: &[&str] = match report {
        SnapshotReport::GeneralLedger => &["start_date", "end_date", "account_number"],
        SnapshotReport::AccountLedger
        | SnapshotReport::AccountPeriodActivity
        | SnapshotReport::IncomeStatement
        | SnapshotReport::CashFlow => &["start_date", "end_date"],
        SnapshotReport::AccountPostings => &["limit", "after_id"],
        SnapshotReport::TrialBalance | SnapshotReport::BalanceSheet => &["as_of_date"],
    };
    let mut fields = disclosure_query(query, allowed)?;
    if matches!(
        report,
        SnapshotReport::AccountLedger
            | SnapshotReport::AccountPeriodActivity
            | SnapshotReport::AccountPostings
    ) {
        let number =
            account.ok_or_else(|| refused("protected account report requires a path account"))?;
        fields.insert("account_number".into(), Value::String(number.to_owned()));
    }
    for key in match report {
        SnapshotReport::IncomeStatement
        | SnapshotReport::CashFlow
        | SnapshotReport::AccountPeriodActivity => &["start_date", "end_date"][..],
        SnapshotReport::BalanceSheet => &["as_of_date"][..],
        _ => &[],
    } {
        if !fields.contains_key(*key) {
            return Err(refused("protected report requires its date selector"));
        }
    }
    if matches!(report, SnapshotReport::AccountPostings) {
        let requested = fields
            .get("limit")
            .and_then(Value::as_str)
            .map(|raw| {
                raw.parse()
                    .map_err(|_| refused("invalid account page limit"))
            })
            .transpose()?;
        let page = PageBudget::from_request(requested, page_limit)?;
        fields.insert("limit".into(), serde_json::json!(page.size()));
    }
    Ok(Value::Object(fields))
}

pub(crate) fn integrity_response(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    query: Option<&str>,
) -> Option<Response> {
    journal_verification_response(graph, headers, mode, query, LEDGER_INTEGRITY)
}

pub(crate) fn checkpoint_candidate_response(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    query: Option<&str>,
) -> Response {
    journal_verification_response(graph, headers, mode, query, LEDGER_CHECKPOINT_CANDIDATE)
        .unwrap_or_else(|| answer(Err(StoreError::NotFound)))
}

pub(crate) fn recovery_readiness_response(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    query: Option<&str>,
) -> Response {
    journal_verification_response(graph, headers, mode, query, LEDGER_RECOVERY_READINESS)
        .unwrap_or_else(|| answer(Err(StoreError::NotFound)))
}

fn journal_verification_response(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    query: Option<&str>,
    operation: &'static str,
) -> Option<Response> {
    with_protected_context_for(
        graph,
        headers,
        mode,
        operation == LEDGER_RECOVERY_READINESS,
        |context, authority, trust| {
            if query.is_some_and(|query| !query.is_empty()) {
                return Err(refused(
                    "ledger verification does not accept query parameters",
                ));
            }
            let parameters = serde_json::json!({});
            let read = ReportRead {
                operation,
                parameters: &parameters,
                budget: trust.ledger_report_budget,
            };
            let journal = historical_verification::load_journal(
                graph.as_ref(),
                context,
                authority,
                read,
                trust.evaluation_budget,
            )?;
            let captured = journal.len();
            let checkpoint = trust
                .ledger_checkpoint
                .as_ref()
                .map(|config| {
                    let now =
                        common::clock::unix_seconds().ok_or_else(journal_trust::unavailable)?;
                    config.verify(context, now)
                })
                .transpose()?;
            let prefix_count = checkpoint
                .as_ref()
                .map(|checkpoint| {
                    usize::try_from(checkpoint.prefix().entries()).map_err(|_| {
                        StoreError::Conflict(
                            "ledger is shorter than the retained checkpoint".into(),
                        )
                    })
                })
                .transpose()?;
            let (mut result, prefix_head) =
                accounting::ledger_book::verify_journal_snapshot_at(journal, prefix_count);
            if operation == LEDGER_RECOVERY_READINESS {
                let checkpoint = checkpoint
                    .as_ref()
                    .ok_or_else(|| refused("recovery preflight requires a retained checkpoint"))?;
                let observed = prefix_head.as_deref().ok_or_else(|| {
                    StoreError::Conflict("live journal did not verify its retained prefix".into())
                })?;
                let now = common::clock::unix_seconds().ok_or_else(journal_trust::unavailable)?;
                let response =
                    security_services::organisation_security::recovery_requirements::preflight(
                        context, authority, checkpoint, &result, captured, observed, now,
                    )?;
                require_json_bytes(&response, read.budget.byte_limit())?;
                return Ok(response);
            }
            if let Some(checkpoint) = checkpoint {
                let now = common::clock::unix_seconds().ok_or_else(journal_trust::unavailable)?;
                checkpoint.require_current(now)?;
                let status = if result["valid"].as_bool() == Some(true) {
                    let head = prefix_head.ok_or_else(|| {
                        StoreError::Conflict(
                            "ledger is shorter than the retained checkpoint".into(),
                        )
                    })?;
                    let observed =
                        LedgerPrefix::from_verified_walk(checkpoint.prefix().entries(), head)?;
                    checkpoint.prefix().require_match(&observed)?;
                    "matched"
                } else {
                    "chain_invalid"
                };
                result["checkpoint"] = serde_json::json!({
                    "status": status, "sequence": checkpoint.sequence(), "digest": checkpoint.digest(),
                    "entries": checkpoint.prefix().entries(), "expires_at": checkpoint.expires_at(),
                });
            } else {
                result["checkpoint"] = serde_json::json!({"status": "unconfigured"});
            }
            if operation == LEDGER_CHECKPOINT_CANDIDATE {
                let candidate =
                    export_requirements::checkpoint_candidate(context, &result, captured)?;
                require_json_bytes(&candidate, read.budget.byte_limit())?;
                return Ok(candidate);
            }
            reports::complete_integrity_report(result, captured, read.budget.byte_limit())
        },
    )
}

pub(crate) fn reconciliation_response(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    bank_account: Option<&str>,
    query: Option<&str>,
) -> Option<Response> {
    let mut response =
        with_protected_context(graph, headers, mode, |context, authority, trust| {
            require_encoded_query(
                query.unwrap_or_default(),
                ByteBudget::new(trust.ledger_report_budget.byte_limit()),
            )?;
            if bank_account.is_some() && query.is_some_and(|query| !query.is_empty()) {
                return Err(refused(
                    "latest reconciliation does not accept query parameters",
                ));
            }
            let (operation, parameters) = match bank_account {
                Some(account) => (
                    RECONCILIATION_LATEST,
                    serde_json::json!({"bank_account": account}),
                ),
                None => (
                    RECONCILIATION_LIST,
                    Value::Object(disclosure_query(
                        query,
                        &["bank_account", "start_date", "end_date"],
                    )?),
                ),
            };
            let read = ReportRead {
                operation,
                parameters: &parameters,
                budget: trust.ledger_report_budget,
            };
            let result = reconciliation_access::read_saved(
                graph.as_ref(),
                context,
                authority,
                read,
                trust.evaluation_budget,
            )?;
            require_json_bytes(&result, read.budget.byte_limit())?;
            Ok(result)
        })?;
    response.extensions_mut().insert(NativeLedgerPage);
    Some(response)
}

pub(crate) fn closed_period_response(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    query: Option<&str>,
) -> Option<Response> {
    with_protected_context(graph, headers, mode, |context, authority, trust| {
        if query.is_some_and(|query| !query.is_empty()) {
            return Err(refused("closed periods do not accept query parameters"));
        }
        let parameters = serde_json::json!({});
        let read = ReportRead {
            operation: CLOSED_PERIODS,
            parameters: &parameters,
            budget: trust.ledger_report_budget,
        };
        let rows = lifecycle_requirements::closed_period_rows(
            graph.as_ref(),
            context,
            authority,
            read,
            trust.evaluation_budget,
        )?;
        let response = accounting::periods::protected_period_listing(&rows);
        require_json_bytes(&response, read.budget.byte_limit())?;
        Ok(response)
    })
}

fn disclosure_query(
    query: Option<&str>,
    allowed: &[&str],
) -> Result<serde_json::Map<String, Value>, StoreError> {
    let mut fields = serde_json::Map::new();
    for (key, value) in url::form_urlencoded::parse(query.unwrap_or_default().as_bytes()) {
        if !allowed.contains(&key.as_ref())
            || fields
                .insert(key.into_owned(), Value::String(value.into_owned()))
                .is_some()
        {
            return Err(refused("invalid or repeated protected report parameter"));
        }
    }
    Ok(fields)
}

fn with_protected_context(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    disclose: impl FnOnce(
        &SecurityContext,
        &StoredAuthority,
        &JournalTrust,
    ) -> Result<Value, StoreError>,
) -> Option<Response> {
    with_protected_context_for(graph, headers, mode, false, disclose)
}

fn with_protected_context_for(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
    recover: bool,
    disclose: impl FnOnce(
        &SecurityContext,
        &StoredAuthority,
        &JournalTrust,
    ) -> Result<Value, StoreError>,
) -> Option<Response> {
    let book = match journal_trust::requested_book(headers) {
        Ok(book) => book,
        Err(error) => return Some(answer(Err(error))),
    };
    let mode = mode
        .map(|Extension(mode)| Ok(mode))
        .unwrap_or_else(|| journal_trust::mode(graph.as_ref(), book));
    let trust = match mode {
        Ok(JournalMode::Legacy) => return None,
        Ok(JournalMode::Protected(trust)) => trust,
        Err(error) => return Some(answer(Err(error))),
    };
    let admission = if recover {
        trusted_recovery_disclosure(graph, headers, book)
    } else {
        trusted_book_disclosure(graph, headers, book)
    };
    let context = match admission {
        Ok(context) => context,
        Err(response) => return Some(*response),
    };
    let response = (|| {
        let authority = trust
            .load(graph.as_ref(), &context)
            .map_err(|error| match error {
                StoreError::Conflict(_) => error,
                _ => journal_trust::unavailable(),
            })?;
        disclose(&context, &authority, &trust)
    })();
    let mut response = answer(response);
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Some(response)
}

#[derive(Default)]
struct ReadQuery {
    limit: Option<usize>,
    after: Option<String>,
    start: Option<String>,
    end: Option<String>,
}

impl ReadQuery {
    fn parse(query: Option<&str>, resource: LedgerResource) -> Result<Self, StoreError> {
        let mut result = Self::default();
        for (key, value) in url::form_urlencoded::parse(query.unwrap_or_default().as_bytes()) {
            match key.as_ref() {
                "limit" if result.limit.is_none() => {
                    result.limit = Some(
                        value
                            .parse()
                            .map_err(|_| refused("invalid ledger page limit"))?,
                    );
                }
                "after_id" if result.after.is_none() => result.after = Some(value.into_owned()),
                "start_date" if resource == LedgerResource::Journal && result.start.is_none() => {
                    result.start = Some(value.into_owned());
                }
                "end_date" if resource == LedgerResource::Journal && result.end.is_none() => {
                    result.end = Some(value.into_owned());
                }
                "cursor" => return Err(refused("protected ledger pages continue with after_id")),
                _ => {
                    return Err(refused(
                        "invalid or repeated protected ledger query parameter",
                    ))
                }
            }
        }
        Ok(result)
    }
}
