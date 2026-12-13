//! Serve protected member invitations using verified recipient and administrator evidence.

use axum::{
    extract::Request,
    http::{header::CACHE_CONTROL, HeaderMap, HeaderValue, Method},
    response::Response,
};
use security_services::book_security::sharing_requirements::{
    authorise_invitation, VerifiedRecipient,
};
use serde_json::Value;
use store::{
    journal_admission::JournalRecordFence, protected_book_sharing::Invitation, read::refused,
    StoreError,
};

use crate::{
    identity,
    journal_trust::JournalTrust,
    journal_workflow::trusted_recovery_admission,
    records::{answer, GraphHandle},
};

pub(crate) fn invitation_book(request: &Request) -> Option<&str> {
    if request.method() != Method::POST {
        return None;
    }
    let path = request.uri().path();
    let path = path.strip_prefix("/records").unwrap_or(path);
    let book = path.strip_prefix("/books/")?.strip_suffix("/members")?;
    (!book.is_empty() && !book.contains('/')).then_some(book)
}

pub(crate) fn invite(
    graph: &GraphHandle,
    headers: &HeaderMap,
    book: &str,
    payload: &Value,
    trust: &JournalTrust,
) -> Response {
    let (context, operation_key) = match trusted_recovery_admission(graph, headers, book) {
        Ok(admitted) => admitted,
        Err(response) => return *response,
    };
    let result = (|| {
        let authority = trust.load(graph.as_ref(), &context)?;
        let role = payload["role"]
            .as_str()
            .ok_or_else(|| refused("invalid role for invitation"))?;
        if !book_sync::sync::ROLES.contains(&role) || role == book_sync::sync::OWNER {
            return Err(refused("invalid role for invitation"));
        }
        let actor = payload["user_id"]
            .as_str()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| refused("invitation requires a recipient"))?;
        let recipient = identity::invitation_recipient(graph, actor)?;
        let mut organisation_membership = None;
        let mut recipient_organisation = None;
        if let Some(owner) = context.organisation().id() {
            match tenancy::organisation::active_membership(graph.as_ref(), owner, actor) {
                Ok(membership) => {
                    if membership["member_user_id"].as_str() != Some(actor)
                        || membership["organisation_id"].as_str() != Some(owner)
                    {
                        return Err(StoreError::Forbidden(
                            "Book invitation recipient is unavailable".into(),
                        ));
                    }
                    organisation_membership = Some(JournalRecordFence::from_platform(
                        tenancy::organisation::ORGANIZATION_MEMBERSHIP,
                        &membership,
                        &["organisation_id", "member_user_id", "status"],
                    )?);
                    recipient_organisation = Some(owner);
                }
                Err(StoreError::NotFound) => {}
                Err(error) => return Err(error),
            }
        }
        let guard = authorise_invitation(
            &context,
            &authority,
            VerifiedRecipient {
                actor_id: actor,
                organisation: recipient_organisation,
            },
            payload,
            trust.ledger_report_budget.byte_limit(),
            trust.evaluation_budget,
            operation_key,
        )?;
        graph.store_invite_protected_member(
            context.scope(),
            Invitation {
                payload,
                security: &guard,
                recipient: &recipient,
                organisation_membership: organisation_membership.as_ref(),
            },
        )
    })();
    let mut response = answer(result);
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
