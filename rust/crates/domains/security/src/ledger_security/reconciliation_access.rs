//! Revalidate a device submission and require confirmation from the ledger commit.

use serde_json::{json, Value};
use vimbai_common::clock::unix_microseconds;
use vimbai_store::{offline_confirmation::OfflineConfirmation, Graph, StoreError};

use crate::{
    context::builder::SecurityContext,
    enforcement::integration::local_runtime::SignedOfflineCommand,
    offline_security::{
        delegated_authority::ReplicaTrust,
        permissions::verification::verify_signed_lease,
        reconciliation::{permission_revalidation, revocation::RevocationState},
        time::trusted_time_contract::TrustedTimeWindow,
        transactions::provisional_evidence::verify_signed_submission,
    },
    policies::registry::StoredAuthority,
    synchronisation_security::{checkpoint_requirements, payload_binding, replay_requirements},
    transaction_security::{
        authorisation, provenance,
        receipts::{
            model::ConfirmedOfflineJournal, transaction_binding::committed_receipt,
            verification::VerifiedOfflineReceipt,
        },
    },
    verification::offline_verification,
};

pub use crate::concurrency_security::duplicate_commit::require_committed as verify_committed_effect;

pub fn confirm(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    trust: &ReplicaTrust<'_>,
    authority: &StoredAuthority,
    time: TrustedTimeWindow,
    envelopes: SignedOfflineCommand<'_>,
    post: impl FnOnce(&Value, &str, OfflineConfirmation, u64) -> Result<Value, StoreError>,
) -> Result<ConfirmedOfflineJournal, StoreError> {
    confirm_with_retained(
        graph,
        context,
        trust,
        authority,
        time,
        envelopes,
        |_| Ok(None),
        post,
    )
}

/// Revalidate one submission with an optional independently retained, signed receipt for its lease.
#[allow(clippy::too_many_arguments)] // Bind retained evidence and posting callback explicitly to the confirmation.
pub fn confirm_with_retained(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    trust: &ReplicaTrust<'_>,
    authority: &StoredAuthority,
    time: TrustedTimeWindow,
    envelopes: SignedOfflineCommand<'_>,
    retained_receipt: impl FnOnce(&str) -> Result<Option<VerifiedOfflineReceipt>, StoreError>,
    post: impl FnOnce(&Value, &str, OfflineConfirmation, u64) -> Result<Value, StoreError>,
) -> Result<ConfirmedOfflineJournal, StoreError> {
    provenance::require_connected(context)?;
    trust.require_current_key(time)?;
    let lease = verify_signed_lease(
        envelopes.lease_envelope,
        trust.issuer_public_key,
        trust.domain,
        context,
        trust.device_id,
        trust.restrictions,
        time,
    )?;
    trust.require_retained_epoch(&lease)?;
    let provisional = verify_signed_submission(
        envelopes.submission_envelope,
        trust.device_public_key,
        &lease,
        trust.restrictions,
        time,
    )?;
    authorisation::require_confirmable(provisional.operation())?;
    let scope = context.scope();
    let head = checkpoint_requirements::load(graph, scope, &lease)?;
    let retained = retained_receipt(lease.digest())?;
    replay_requirements::check_order(graph, scope, lease.device_id(), &provisional, head.as_ref())?;
    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("offline confirmation clock unavailable".into()))?;
    let current_epoch = RevocationState::from_authority(
        trust.domain.clone(),
        trust.device_id.to_owned(),
        trust.expected_revocation_epoch.to_owned(),
        false,
    )?;
    let current = permission_revalidation::revalidate(
        &provisional,
        &lease,
        context,
        authority,
        &current_epoch,
        now,
    )?;
    let input = payload_binding::posting_input(
        &current,
        u64::try_from(now.div_euclid(1_000_000))
            .map_err(|_| StoreError::Graph("invalid offline confirmation time".into()))?,
    )?;
    let anchor = provisional.anchor();
    let operation_key = json!([
        "offline-journal-confirmation",
        lease.digest(),
        anchor.sequence()
    ])
    .to_string();
    let proof = OfflineConfirmation::from_verified_submission(
        scope,
        lease.digest().to_owned(),
        anchor.sequence(),
        anchor.submission_digest().to_owned(),
        provisional.previous_submission().map(str::to_owned),
        envelopes.device_fence.clone(),
    )?;
    let proof = match retained {
        Some(receipt) => offline_verification::require_retained_confirmation(
            proof,
            scope,
            &lease,
            head.as_ref(),
            receipt,
        )?,
        None => proof,
    };
    let expires_at = trust
        .key_expiry
        .map_or(current.deadline(), |key| key.min(current.deadline()));
    let journal = post(&input, &operation_key, proof, expires_at)?;
    committed_receipt(graph, scope, &lease, anchor, &journal)
}

pub(crate) fn reconciliation_command(
    payload: &Value,
    digits: std::num::NonZeroUsize,
) -> Result<Value, StoreError> {
    use crate::{
        foundation::validation::identifier,
        monetary_security::precision::input_validation::check_stored_amount,
    };
    use vimbai_store::{
        amounts::wire,
        read::{journal_amount, refused},
    };

    let fields = payload
        .as_object()
        .ok_or_else(|| refused("reconciliation input must be an object"))?;
    if fields.keys().any(|key| {
        !matches!(
            key.as_str(),
            "bank_account" | "statement_date" | "statement_balance"
        )
    }) {
        return Err(refused("unexpected protected reconciliation input"));
    }
    let account = payload["bank_account"]
        .as_str()
        .ok_or_else(|| refused("bank account is required"))?;
    identifier(account).map_err(|error| refused(error.code()))?;
    let date = payload["statement_date"]
        .as_str()
        .filter(|date| super::historical_access::is_business_date(date))
        .ok_or_else(|| refused("a valid statement date is required"))?;
    check_stored_amount(&payload["statement_balance"], digits)?;
    let balance = wire(&journal_amount(payload, "statement_balance")?);
    Ok(json!({"bank_account": account, "statement_date": date, "statement_balance": balance}))
}

pub(crate) fn require_disclosable_effect(
    record: &Value,
    command: &Value,
    digits: std::num::NonZeroUsize,
) -> Result<(), StoreError> {
    project_saved(
        vec![(
            vimbai_store::BANK_RECONCILIATION.label.to_owned(),
            record.clone(),
        )],
        command,
        true,
        digits,
    )?;
    Ok(())
}

pub(crate) fn disclose_saved_effect(
    record: Value,
    command: &Value,
    digits: std::num::NonZeroUsize,
) -> Result<Value, StoreError> {
    project_saved(
        vec![(vimbai_store::BANK_RECONCILIATION.label.to_owned(), record)],
        command,
        true,
        digits,
    )?
    .pop()
    .ok_or_else(|| StoreError::Conflict("protected reconciliation result is missing".into()))
}

/// Read saved accounting reconciliations under an independent Book permission.
pub fn read_saved(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    read: vimbai_store::protected_reporting::ReportRead<'_>,
    budget: crate::evaluation::EvaluationBudget,
) -> Result<Value, StoreError> {
    use vimbai_store::protected_reporting::{RECONCILIATION_LATEST, RECONCILIATION_LIST};

    let latest = match read.operation {
        RECONCILIATION_LATEST => true,
        RECONCILIATION_LIST => false,
        _ => {
            return Err(vimbai_store::read::refused(
                "invalid reconciliation operation",
            ))
        }
    };
    let rows = crate::book_security::reporting_disclosure::read_report_rows(
        graph, context, authority, read, budget,
    )?;
    let mut projected = project_saved(rows, read.parameters, latest, budget.decimal_digits)?;
    if latest {
        projected.pop().ok_or(StoreError::NotFound)
    } else {
        Ok(Value::Array(projected))
    }
}

fn project_saved(
    rows: Vec<(String, Value)>,
    parameters: &Value,
    latest: bool,
    digits: std::num::NonZeroUsize,
) -> Result<Vec<Value>, StoreError> {
    use crate::{
        enforcement::field_disclosure,
        monetary_security::precision::input_validation::check_stored_amount,
    };
    use vimbai_store::{read::field, BANK_RECONCILIATION};

    const SUMMARY: &[&str] = &[
        "id",
        "book_id",
        "bank_account_number",
        "bank_name",
        "statement_date",
        "statement_balance",
        "book_balance",
        "bank_charges",
        "interest_earned",
        "insufficient_funds",
        "adjusted_bank_balance",
        "adjusted_book_balance",
        "difference",
        "is_reconciled",
        "reconciled_date",
        "created_at",
    ];
    const JOURNAL_FIELDS: &[&str] = &[
        "transaction_date",
        "description",
        "debit",
        "credit",
        "running_balance",
        "reference",
        "matched",
        "match_type",
        "matched_entry_id",
    ];
    const AMOUNTS: &[&str] = &[
        "statement_balance",
        "book_balance",
        "bank_charges",
        "interest_earned",
        "insufficient_funds",
        "adjusted_bank_balance",
        "adjusted_book_balance",
        "difference",
    ];
    let invalid =
        || StoreError::Conflict("saved reconciliation is outside the protected selector".into());
    let check_amounts = |record: &Value, keys: &[&str]| {
        for key in keys {
            if let Some(value) = record.get(*key) {
                check_stored_amount(value, digits).map_err(|_| {
                    StoreError::Conflict("saved reconciliation has an inexact amount".into())
                })?;
            }
        }
        Ok::<(), StoreError>(())
    };
    if latest && rows.len() > 1 {
        return Err(invalid());
    }
    let wanted = parameters.get("bank_account").and_then(Value::as_str);
    let from = parameters.get("start_date").and_then(Value::as_str);
    let until = parameters.get("end_date").and_then(Value::as_str);
    let mut projected = rows
        .into_iter()
        .map(|(kind, row)| {
            let date = field(&row, "statement_date");
            let account = field(&row, "bank_account_number");
            if kind != BANK_RECONCILIATION.label
                || account.is_empty()
                || !super::historical_access::is_business_date(date)
                || wanted.is_some_and(|wanted| account != wanted)
                || from.is_some_and(|from| date < from)
                || until.is_some_and(|until| date > until)
            {
                return Err(invalid());
            }
            check_amounts(&row, AMOUNTS)?;
            let mut output = field_disclosure::fields(&row, SUMMARY)?;
            if latest {
                let lines = row["journal_entries"].as_array().ok_or_else(invalid)?;
                let lines = lines
                    .iter()
                    .map(|line| {
                        check_amounts(line, &["debit", "credit", "running_balance"])?;
                        field_disclosure::fields(line, JOURNAL_FIELDS).map(Value::Object)
                    })
                    .collect::<Result<Vec<_>, StoreError>>()?;
                output.insert("journal_entries".into(), Value::Array(lines));
            }
            Ok(Value::Object(output))
        })
        .collect::<Result<Vec<_>, StoreError>>()?;
    projected.sort_by(|one, two| {
        field(two, "statement_date")
            .cmp(field(one, "statement_date"))
            .then(field(two, "created_at").cmp(field(one, "created_at")))
            .then(field(two, "id").cmp(field(one, "id")))
    });
    Ok(projected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_rejects_a_different_account_and_non_scalar_metadata() {
        let budget = std::num::NonZeroUsize::new(12).unwrap();
        let selected = json!({"bank_account": "1000"});
        let mut row = json!({
            "id": "saved", "bank_account_number": "2000", "statement_date": "2026-12-05",
            "journal_entries": []
        });
        let label = || vimbai_store::BANK_RECONCILIATION.label.to_owned();
        assert!(project_saved(vec![(label(), row.clone())], &selected, true, budget).is_err());
        row["bank_account_number"] = json!("1000");
        row["bank_name"] = json!({"unknown": "nested data"});
        assert!(project_saved(vec![(label(), row)], &selected, true, budget).is_err());
    }
}
