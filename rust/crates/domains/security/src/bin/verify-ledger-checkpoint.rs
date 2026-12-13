//! Verify retained checkpoint evidence against an independently computed journal prefix.
#![forbid(unsafe_code)]

use std::{env, error::Error, fs::File, io, num::NonZeroUsize, process::ExitCode};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Deserialize;
use serde_json::json;
use vimbai_service_security::{
    key_policy::security_domains::KeyDomain,
    resource_security::{admission_control::read_complete, budgets::ByteBudget},
    verification::{
        evidence_verification::verify_signed_checkpoint, policy_verification::LedgerCheckpointPin,
        recovery_verification::advance_checkpoint, transaction_verification::LedgerPrefix,
    },
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Trust {
    book_id: String,
    organisation_id: Option<String>,
    spki_der_base64: String,
    pin: LedgerCheckpointPin,
    observed_prefix: LedgerPrefix,
    previous_prefix: Option<LedgerPrefix>,
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args_os().skip(1);
    let trust_path = arguments
        .next()
        .ok_or("missing trusted configuration path")?;
    let budget = arguments.next().and_then(|value| value.into_string().ok())
        .ok_or("usage: verify-ledger-checkpoint TRUST.json MAX_DOCUMENT_BYTES [PREVIOUS.json] < checkpoint.json")?
        .parse::<NonZeroUsize>()?;
    let previous_path = arguments.next();
    if arguments.next().is_some() {
        return Err("too many checkpoint verifier arguments".into());
    }
    let budget_bytes = ByteBudget::new(budget);
    let trust: Trust =
        serde_json::from_slice(&read_complete(File::open(trust_path)?, budget_bytes)?)?;
    let signed = String::from_utf8(read_complete(io::stdin().lock(), budget_bytes)?)?;
    let domain = KeyDomain::new(trust.book_id, trust.organisation_id)?;
    let key = STANDARD.decode(trust.spki_der_base64)?;
    let now =
        vimbai_common::clock::unix_seconds().ok_or("checkpoint verification clock unavailable")?;

    let checkpoint = verify_signed_checkpoint(&domain, &key, &signed, budget, now)?;
    let pin = match (previous_path, trust.previous_prefix) {
        (Some(path), Some(prefix)) => {
            let signed_previous =
                String::from_utf8(read_complete(File::open(path)?, budget_bytes)?)?;
            let previous = verify_signed_checkpoint(&domain, &key, &signed_previous, budget, now)?;
            advance_checkpoint(
                &trust.pin,
                &previous,
                &checkpoint,
                &prefix,
                &trust.observed_prefix,
                now,
            )?
        }
        (None, None) => {
            trust.pin.require_retained(&checkpoint)?;
            checkpoint.prefix().require_match(&trust.observed_prefix)?;
            trust.pin
        }
        _ => {
            return Err(
                "checkpoint advancement requires a previous envelope and its observed prefix"
                    .into(),
            )
        }
    };
    println!(
        "{}",
        json!({
            "book_id": domain.book_id(), "organisation_id": domain.organisation_id(),
            "pin": pin, "prefix": checkpoint.prefix(),
        })
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
