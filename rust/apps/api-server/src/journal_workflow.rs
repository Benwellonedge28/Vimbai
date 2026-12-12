//! Orchestrate workflow review without granting authority to legacy task records.

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::Response,
    Extension, Json,
};
use security_services::{
    context::{
        authentication_evidence::AuthenticationEvidence, book::Book, builder::SecurityContext,
        organisation::Organisation,
    },
    enforcement::integration::api::protected_operation_key,
    transaction_security::signing::{
        provider_contract::{CollectedReview, JournalWorkflowSigner},
        requirements,
    },
};
use serde_json::{json, Value};
use store::StoreError;
use workflow::protected_journal::{self, ReviewBinding};

use crate::{
    accounting_book::with_journal_request,
    journal_trust::{self, JournalMode, JournalTrust},
    records::{answer, GraphHandle},
};

pub(crate) fn trusted_journal_admission<'a>(
    graph: &GraphHandle,
    headers: &'a HeaderMap,
    book_id: &str,
) -> Result<(SecurityContext, &'a str), Box<Response>> {
    let (authentication, identity_fences) =
        crate::identity::verified_journal_authentication(graph, headers)?;
    let context = trusted_book_admission(graph, book_id, authentication, identity_fences)?;
    Ok((context, operation_key(headers)?))
}

pub(crate) fn trusted_recovery_admission<'a>(
    graph: &GraphHandle,
    headers: &'a HeaderMap,
    book_id: &str,
) -> Result<(SecurityContext, &'a str), Box<Response>> {
    let context = trusted_recovery_disclosure(graph, headers, book_id)?;
    Ok((context, operation_key(headers)?))
}

fn operation_key(headers: &HeaderMap) -> Result<&str, Box<Response>> {
    let mut keys = headers.get_all("idempotency-key").iter();
    let key = keys.next().and_then(|header| header.to_str().ok());
    if keys.next().is_some() {
        return Err(response(store::read::refused(
            "supply exactly one idempotency key",
        )));
    }
    protected_operation_key(key).map_err(response)
}

pub(crate) fn trusted_book_admission(
    graph: &GraphHandle,
    book_id: &str,
    authentication: AuthenticationEvidence,
    identity_fences: [store::journal_admission::JournalRecordFence; 2],
) -> Result<SecurityContext, Box<Response>> {
    trusted_book_admission_for(
        graph,
        book_id,
        authentication,
        identity_fences,
        Admission::Write,
    )
}

pub(crate) fn trusted_book_disclosure(
    graph: &GraphHandle,
    headers: &HeaderMap,
    book_id: &str,
) -> Result<SecurityContext, Box<Response>> {
    let (authentication, identity_fences) =
        crate::identity::verified_journal_authentication(graph, headers)?;
    trusted_book_admission_for(
        graph,
        book_id,
        authentication,
        identity_fences,
        Admission::Read,
    )
}

pub(crate) fn trusted_recovery_disclosure(
    graph: &GraphHandle,
    headers: &HeaderMap,
    book_id: &str,
) -> Result<SecurityContext, Box<Response>> {
    let (authentication, identity_fences) =
        crate::identity::verified_journal_authentication(graph, headers)?;
    trusted_book_admission_for(
        graph,
        book_id,
        authentication,
        identity_fences,
        Admission::Recover,
    )
}

#[derive(Clone, Copy)]
enum Admission {
    Read,
    Write,
    Recover,
}

fn trusted_book_admission_for(
    graph: &GraphHandle,
    book_id: &str,
    authentication: AuthenticationEvidence,
    identity_fences: [store::journal_admission::JournalRecordFence; 2],
    admission: Admission,
) -> Result<SecurityContext, Box<Response>> {
    let forbidden = || {
        StoreError::Forbidden(
            match admission {
                Admission::Write => "Book write permission is required",
                Admission::Read => "Book read permission is required",
                Admission::Recover => "Book recovery requires active security administration",
            }
            .into(),
        )
    };
    let actor_id = authentication.actor().id();
    let admission = match admission {
        Admission::Write => {
            tenancy::access::protected_journal_membership(graph.as_ref(), actor_id, book_id)
        }
        Admission::Read => {
            tenancy::access::protected_journal_read_membership(graph.as_ref(), actor_id, book_id)
        }
        Admission::Recover => {
            tenancy::access::protected_recovery_membership(graph.as_ref(), actor_id, book_id)
        }
    };
    let (access, tenancy_fences) = admission
        .map_err(|error| match error {
            StoreError::NotFound | StoreError::Forbidden(_) => forbidden(),
            _ => journal_trust::unavailable(),
        })
        .map_err(response)?;
    let scope = store::BookScope::new(actor_id, book_id);
    let admission = store::journal_admission::JournalAdmissionFence::from_verified_evidence(
        &scope,
        identity_fences,
        tenancy_fences,
    )
    .map_err(|_| response(forbidden()))?;
    let now = common::clock::unix_seconds()
        .and_then(|now| i64::try_from(now).ok())
        .ok_or_else(|| response(journal_trust::unavailable()))?;
    let context = Organisation::from_tenancy(access.organisation_id)
        .and_then(|organisation| Book::from_tenancy(scope, &access.book_id, organisation))
        .and_then(|book| SecurityContext::from_admission(authentication, book, None, None, now))
        .map_err(|_| response(forbidden()))?;
    context.with_journal_admission(admission).map_err(response)
}

fn response(error: StoreError) -> Box<Response> {
    Box::new(answer(Err(error)))
}

fn review_mode(
    graph: &GraphHandle,
    headers: &HeaderMap,
    mode: Option<Extension<JournalMode>>,
) -> Result<std::sync::Arc<JournalTrust>, StoreError> {
    let book = journal_trust::requested_book(headers)?;
    match mode
        .map(|Extension(mode)| Ok(mode))
        .unwrap_or_else(|| journal_trust::mode(graph.as_ref(), book))?
    {
        JournalMode::Protected(trust) => Ok(trust),
        JournalMode::Legacy => Err(StoreError::Forbidden(
            "Book has no protected journal workflow".into(),
        )),
    }
}

pub(crate) async fn start(
    State(graph): State<GraphHandle>,
    mode: Option<Extension<JournalMode>>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    let trust = match review_mode(&graph, &headers, mode) {
        Ok(trust) => trust,
        Err(error) => return answer(Err(error)),
    };
    let book_id = match journal_trust::requested_book(&headers) {
        Ok(id) => id,
        Err(error) => return answer(Err(error)),
    };
    let (context, key) = match trusted_journal_admission(&graph, &headers, book_id) {
        Ok(admitted) => admitted,
        Err(response) => return *response,
    };
    answer((|| {
        let authority = trust.load(graph.as_ref(), &context)?;
        let reviewers: Vec<String> =
            serde_json::from_value(payload["reviewers"].clone()).map_err(|_| {
                store::read::refused("journal reviewers must be an array of user identifiers")
            })?;
        with_journal_request(
            &context,
            &payload["journal"],
            trust.evaluation_budget,
            Some(trust.journal_amount_limits),
            "post",
            |_, request, approval| {
                if approval.is_some() {
                    return Err(store::read::refused(
                        "a review starts with a journal command",
                    ));
                }
                let (terms, guard) = requirements::prepare(
                    &context,
                    request,
                    &authority,
                    trust.evaluation_budget,
                    key,
                )?;
                if reviewers.len() != terms.required_reviewers {
                    return Err(store::read::refused(
                        "reviewer roster must match the configured journal quorum",
                    ));
                }
                let binding = ReviewBinding {
                    authority_revision: terms.authority_revision,
                    command_sha256: terms.command_sha256,
                    operation_key_sha256: terms.operation_key_sha256,
                    expires_at: terms.expires_at,
                };
                let guard = guard.before_unix_seconds(binding.expires_at)?;
                let review = protected_journal::start(
                    graph.as_ref(),
                    context.scope(),
                    &binding,
                    &reviewers,
                    &guard,
                )?;
                Ok(json!({"review_id": review.id, "expires_at": review.binding.expires_at}))
            },
        )
    })())
}

pub(crate) async fn advance(
    State(graph): State<GraphHandle>,
    mode: Option<Extension<JournalMode>>,
    headers: HeaderMap,
    Path((review_id, operation)): Path<(String, String)>,
    Json(payload): Json<Value>,
) -> Response {
    let vote = match operation.as_str() {
        "approve" => true,
        "proof" => false,
        _ => return answer(Err(StoreError::NotFound)),
    };
    let trust = match review_mode(&graph, &headers, mode) {
        Ok(trust) => trust,
        Err(error) => return answer(Err(error)),
    };
    let book_id = match journal_trust::requested_book(&headers) {
        Ok(id) => id,
        Err(error) => return answer(Err(error)),
    };
    let (context, key) = match trusted_journal_admission(&graph, &headers, book_id) {
        Ok(admitted) => admitted,
        Err(response) => return *response,
    };
    answer((|| {
        let authority = trust.load(graph.as_ref(), &context)?;
        let action = if vote { "approve" } else { "post" };
        with_journal_request(
            &context,
            &payload["journal"],
            trust.evaluation_budget,
            Some(trust.journal_amount_limits),
            action,
            |posting, request, approval| {
                if approval.is_some() {
                    return Err(store::read::refused(
                        "review operations require the original journal command",
                    ));
                }
                let (terms, guard) = requirements::prepare(
                    &context,
                    request,
                    &authority,
                    trust.evaluation_budget,
                    key,
                )?;
                let review =
                    protected_journal::get(graph.as_ref(), context.scope(), &review_id, &guard)?;
                if review.binding.authority_revision != terms.authority_revision
                    || review.binding.command_sha256 != terms.command_sha256
                    || review.binding.operation_key_sha256 != terms.operation_key_sha256
                    || review.reviewers().count() != terms.required_reviewers
                {
                    return Err(StoreError::Conflict(
                        "journal review no longer matches the requested operation".into(),
                    ));
                }
                let guard = guard.before_unix_seconds(review.binding.expires_at)?;
                if vote {
                    protected_journal::approve(graph.as_ref(), context.scope(), &review, &guard)?;
                    return Ok(json!({"review_id": review.id, "approved": true}));
                }
                let approved_at = protected_journal::approved_at(
                    graph.as_ref(),
                    context.scope(),
                    &review,
                    &guard,
                )?;
                let reviewers: Vec<_> = review.reviewers().map(str::to_owned).collect();
                let directory = std::env::var_os("VIMBAI_JOURNAL_WORKFLOW_SIGNING_DIRECTORY")
                    .filter(|value| !value.is_empty())
                    .ok_or_else(journal_trust::unavailable)?;
                let name = format!(
                    "{}.pk8",
                    store::journal_security::security_authority_head_id(book_id)
                );
                let signer =
                    JournalWorkflowSigner::from_file(&std::path::Path::new(&directory).join(name))?;
                let canonical =
                    serde_json::to_vec(posting).map_err(|_| journal_trust::unavailable())?;
                let proof = signer.issue(
                    graph.as_ref(),
                    guard,
                    &context,
                    &authority,
                    &canonical,
                    key,
                    CollectedReview {
                        approval_id: &review.id,
                        reviewers: &reviewers,
                        approved_at,
                        expires_at: review.binding.expires_at,
                    },
                )?;
                Ok(json!({"review_id": review.id, "security_approval": proof}))
            },
        )
    })())
}
