//! Hosted entry points for explicitly delegated manual journal posting.

use axum::{extract::State, http::HeaderMap, response::Response, Extension, Json};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use security_services::{
    delegation::grants::SignedGrant,
    transaction_security::{
        commit::fencing_contract::{self, JournalDelegationProof},
        replay::nonce_policy,
    },
};
use serde::Deserialize;
use serde_json::Value;
use store::{read::refused, StoreError};

use crate::{
    accounting_book::with_journal_request,
    journal_trust::{self, JournalMode},
    journal_workflow::trusted_journal_admission,
    records::{answer, GraphHandle},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChallengeRequest {
    journal: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PostRequest {
    journal: Value,
    nonce: String,
    leaf_spki_base64: String,
    proof: String,
    grants: Vec<GrantRequest>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GrantRequest {
    envelope: String,
    issuer_spki_base64: String,
}

pub(crate) async fn challenge(
    State(graph): State<GraphHandle>,
    mode: Option<Extension<JournalMode>>,
    headers: HeaderMap,
    Json(body): Json<ChallengeRequest>,
) -> Response {
    let (context, key, trust) = match admit(&graph, &headers, mode) {
        Ok(admission) => admission,
        Err(response) => return *response,
    };
    answer((|| {
        let authority = trust.load(graph.as_ref(), &context)?;
        with_journal_request(
            &context,
            &body.journal,
            trust.evaluation_budget,
            Some(trust.journal_amount_limits),
            "post",
            |_, request, approval| {
                if approval.is_some() {
                    return Err(refused(
                        "delegated journal challenge accepts a manual posting command",
                    ));
                }
                nonce_policy::issue_journal_challenge(
                    graph.as_ref(),
                    &context,
                    &authority,
                    request,
                    trust.evaluation_budget,
                    key,
                )
            },
        )
    })())
}

pub(crate) async fn post_entry(
    State(graph): State<GraphHandle>,
    mode: Option<Extension<JournalMode>>,
    headers: HeaderMap,
    Json(body): Json<PostRequest>,
) -> Response {
    let (context, key, trust) = match admit(&graph, &headers, mode) {
        Ok(admission) => admission,
        Err(response) => return *response,
    };
    answer((|| {
        let authority = trust.load(graph.as_ref(), &context)?;
        with_journal_request(
            &context,
            &body.journal,
            trust.evaluation_budget,
            Some(trust.journal_amount_limits),
            "post",
            |posting, request, approval| {
                if approval.is_some() {
                    return Err(refused(
                        "delegated journal does not accept a separate approval envelope",
                    ));
                }
                let issuer_keys = body
                    .grants
                    .iter()
                    .map(|grant| {
                        STANDARD
                            .decode(&grant.issuer_spki_base64)
                            .map_err(|_| refused("invalid delegation issuer key"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let grants: Vec<_> = body
                    .grants
                    .iter()
                    .zip(&issuer_keys)
                    .map(|(grant, key)| SignedGrant {
                        envelope: &grant.envelope,
                        issuer_spki: key,
                    })
                    .collect();
                let leaf = STANDARD
                    .decode(&body.leaf_spki_base64)
                    .map_err(|_| refused("invalid delegation leaf key"))?;
                let guard = fencing_contract::prepare_delegated_journal(
                    graph.as_ref(),
                    &context,
                    &authority,
                    request,
                    trust.evaluation_budget,
                    key,
                    JournalDelegationProof {
                        nonce: &body.nonce,
                        grants: &grants,
                        leaf_spki: &leaf,
                        envelope: &body.proof,
                    },
                )?;
                accounting::ledger_book::create_protected_entry(
                    graph.as_ref(),
                    context.scope(),
                    posting,
                    &guard,
                )
            },
        )
    })())
}

fn admit<'a>(
    graph: &GraphHandle,
    headers: &'a HeaderMap,
    mode: Option<Extension<JournalMode>>,
) -> Result<
    (
        security_services::context::builder::SecurityContext,
        &'a str,
        std::sync::Arc<journal_trust::JournalTrust>,
    ),
    Box<Response>,
> {
    let respond = |error| Box::new(answer(Err(error)));
    let book = journal_trust::requested_book(headers).map_err(respond)?;
    let mode = mode
        .map(|Extension(mode)| Ok(mode))
        .unwrap_or_else(|| journal_trust::mode(graph.as_ref(), book))
        .map_err(respond)?;
    let JournalMode::Protected(trust) = mode else {
        return Err(respond(StoreError::Forbidden(
            "Book has no protected journal delegation".into(),
        )));
    };
    let (context, key) = trusted_journal_admission(graph, headers, book)?;
    Ok((context, key, trust))
}
