#![forbid(unsafe_code)]
//! mfa-auth-service: the second factor a person carries.
//!
//! This sits beside single sign-on because both answer the same question - is this really them - and neither is a
//! business domain. What it holds is the enrolment (a shared secret and a set of backup codes) and the short-lived
//! challenges raised to prove possession.
//!
//! What is promised, each pinned by a test:
//!
//! * MFA is self-service only: asking to enrol or verify someone else is refused (403) rather than quietly ignored, and
//!   in a Book several people share each person's enrolment and challenges are their own;
//! * enrolling again replaces the previous secret and codes rather than holding two, and answers the secret, the
//!   otpauth address a client renders as a QR code, and eight backup codes. The codes are stored only as hashes;
//! * verifying someone who never enrolled answers that MFA is not set up rather than failing an unknown code;
//! * a code is good only if the person's authenticator app shows it ([`crate::totp`]), and only once. The shipped service
//!   accepted any six digits, and an earlier port kept that; it was never verification, so it is gone. An enrolment made
//!   while that was so holds a secret drawn from the clock, so it no longer counts and the person enrols again;
//! * five wrong codes in a row stop the checking for a quarter of an hour, because six digits can be guessed by anyone
//!   allowed to keep guessing;
//! * a challenge is raised for the caller alone, lasts five minutes, and is spent when it verifies. A wrong code does
//!   not spend it, an expired one is dropped and answers expired, and another person's challenge is missing rather than
//!   refused.
//!
//! The clock is the server's. A caller who could name the moment could replay an old code by naming an old moment.

use serde_json::{json, Value};

use vimbai_store::read::{field, refused, text, whole};
use vimbai_store::{BookScope, BookTextQuery, Graph, RecordKind, Records, StoreError};

use crate::{recovery, totp};

/// A person's second factor: one secret and a set of backup codes.
pub const ENROLMENT: RecordKind = RecordKind::new("MfaEnrolment", "OWNS_MFA_ENROLMENT");

/// A short-lived challenge, raised to prove possession.
pub const CHALLENGE: RecordKind = RecordKind::new("MfaChallenge", "OWNS_MFA_CHALLENGE");

/// One checked code, right or wrong. It is written with the enrolment it was checked against, and never holds the code.
pub const ATTEMPT: RecordKind = RecordKind::new("MfaAttempt", "OWNS_MFA_ATTEMPT");

/// How long a challenge lasts.
pub const CHALLENGE_MINUTES: i64 = 5;

/// How many backup codes an enrolment carries.
pub const BACKUP_CODES: usize = 8;

/// Wrong codes in a row before checking stops for a while.
pub const WRONG_CODES: u64 = 5;

/// How long checking stops for.
pub const LOCK_MINUTES: u64 = 15;

/// The only method there is a way to check. A code sent by text or email would need something to send it.
const METHOD: &str = "totp";

/// How one code fared.
#[derive(Debug, PartialEq, Eq)]
enum Checked {
    NotEnrolled,
    Locked,
    Wrong,
    Good,
}

fn server_seconds() -> Result<u64, StoreError> {
    vimbai_common::clock::unix_seconds()
        .ok_or_else(|| StoreError::Graph("identity clock unavailable".to_string()))
}

fn iso(seconds: u64) -> String {
    let micros = i64::try_from(seconds)
        .unwrap_or_default()
        .saturating_mul(1_000_000);
    crate::clock::to_iso(micros)
}

/// MFA is self-service: nobody acts on another person's second factor.
fn only_oneself(scope: &BookScope, payload: &Value) -> Result<(), StoreError> {
    let asked_for = text(payload, "user_id");
    if asked_for.is_empty() || asked_for == scope.user_id {
        return Ok(());
    }
    Err(StoreError::Forbidden(
        "MFA operations are self-service only".to_string(),
    ))
}

/// The caller's own records of one kind. A Book can have several people in it, so the Book alone is not enough.
fn own(
    graph: &(impl Graph + ?Sized),
    kind: RecordKind,
    scope: &BookScope,
    limit: usize,
) -> Result<Vec<Value>, StoreError> {
    Records::new(graph, kind).list_by_text(
        scope,
        BookTextQuery {
            equals: Some(("user_id", &scope.user_id)),
            missing: None,
            order_by: "created_at",
            descending: true,
            after_id: None,
            limit,
        },
    )
}

/// The caller's enrolment, whatever its age.
fn held_enrolment(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Option<Value>, StoreError> {
    Ok(own(graph, ENROLMENT, scope, 1)?.into_iter().next())
}

/// The caller's enrolment, if it can be relied on. One without a revision predates real code checking.
fn enrolment_of(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Option<Value>, StoreError> {
    Ok(held_enrolment(graph, scope)?.filter(|held| !field(held, "revision").is_empty()))
}

/// Check one code against the caller's enrolment and record the outcome.
///
/// The outcome is written only if the enrolment is still the one that was read, so two requests carrying the same code
/// cannot both succeed and a burst of guesses cannot outrun the count. The one that loses is answered as a conflict.
fn check(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    at: u64,
) -> Result<Checked, StoreError> {
    let Some(held) = enrolment_of(graph, scope)? else {
        return Ok(Checked::NotEnrolled);
    };
    let number = |name: &str| held.get(name).and_then(Value::as_u64).unwrap_or(0);
    if at < number("locked_until") {
        return Ok(Checked::Locked);
    }
    let matched = totp::verify_at(field(&held, "secret"), code, at, totp::DRIFT_STEPS)
        .filter(|step| *step > number("last_step"));
    let mut patch = json!({ "revision": vimbai_common::ids::service_id() });
    match matched {
        Some(step) => {
            patch["last_step"] = json!(step);
            patch["wrong_codes"] = json!(0);
        }
        None => {
            let wrong = number("wrong_codes") + 1;
            let locked = wrong >= WRONG_CODES;
            patch["wrong_codes"] = json!(if locked { 0 } else { wrong });
            if locked {
                patch["locked_until"] = json!(at + LOCK_MINUTES * 60);
            }
        }
    }
    Records::new(graph, ENROLMENT).archive_revision(
        scope,
        field(&held, "id"),
        field(&held, "revision"),
        &patch,
        ATTEMPT,
        &json!({
            "id": vimbai_common::ids::service_id(),
            "enrolment_id": field(&held, "id"),
            "verified": matched.is_some(),
            "attempted_at": iso(at),
        }),
    )?;
    Ok(if matched.is_some() {
        Checked::Good
    } else {
        Checked::Wrong
    })
}

/// `POST /setup`: enrol the caller, replacing whatever was there.
pub fn setup(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    only_oneself(scope, payload)?;
    let secret = totp::secret();
    let (mut codes, mut hashes) = recovery::issue(&scope.user_id);
    codes.truncate(BACKUP_CODES);
    hashes.truncate(BACKUP_CODES);
    let records = Records::new(graph, ENROLMENT);
    // the person is stamped on the record from the scope, so it is not written again here
    let mut fields = json!({
        "secret": secret,
        "backup_codes": hashes,
        "enrolled_at": iso(server_seconds()?),
        "revision": vimbai_common::ids::service_id(),
        "last_step": 0,
        "wrong_codes": 0,
        "locked_until": 0,
    });
    match held_enrolment(graph, scope)? {
        Some(held) => {
            records.update(scope, field(&held, "id"), &fields)?;
        }
        None => {
            fields["id"] = json!(vimbai_common::ids::service_id());
            records.create(scope, &fields)?;
        }
    }
    Ok(json!({
        "user_id": scope.user_id,
        "secret": secret,
        "qr_uri": totp::provisioning_uri(&scope.user_id, &secret),
        "backup_codes": codes,
    }))
}

/// `POST /verify`: check the caller's code against their own enrolment.
pub fn verify(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    verify_as_of(graph, scope, payload, server_seconds()?)
}

fn verify_as_of(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    at: u64,
) -> Result<Value, StoreError> {
    only_oneself(scope, payload)?;
    let message = match check(graph, scope, &text(payload, "code"), at)? {
        Checked::Good => {
            // the shipped service handed back a token shaped like this. It opens nothing: no door in Vimbai accepts it
            let token = vimbai_common::hash::sha256_hex(
                format!("{}{}", scope.user_id, vimbai_common::ids::service_id()).as_bytes(),
            );
            return Ok(json!({
                "verified": true,
                "user_id": scope.user_id,
                "message": "MFA verification successful",
                "access_token": token,
            }));
        }
        Checked::NotEnrolled => "MFA not set up for this user",
        Checked::Locked => "Too many wrong codes. Try again later.",
        Checked::Wrong => "Invalid MFA code",
    };
    Ok(json!({
        "verified": false,
        "user_id": scope.user_id,
        "message": message,
    }))
}

/// `POST /challenge`: raise a five-minute challenge for the caller, answered with a code from their app.
pub fn raise_challenge(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    raise_challenge_as_of(graph, scope, payload, server_seconds()?)
}

fn raise_challenge_as_of(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    at: u64,
) -> Result<Value, StoreError> {
    only_oneself(scope, payload)?;
    let method = text(payload, "method");
    if !method.is_empty() && method != METHOD {
        return Err(refused(
            "only codes from an authenticator app are supported",
        ));
    }
    let challenge_id = vimbai_common::ids::service_id().replace('-', "");
    Records::new(graph, CHALLENGE).create(
        scope,
        &json!({
            "id": vimbai_common::ids::service_id(),
            "challenge_id": challenge_id,
            "method": METHOD,
            "expires_at_unix": at + CHALLENGE_MINUTES as u64 * 60,
            "raised_at": iso(at),
        }),
    )?;
    Ok(json!({
        "challenge_id": challenge_id,
        "method": METHOD,
        "expires_in_minutes": CHALLENGE_MINUTES,
    }))
}

/// `POST /challenge/{id}/verify`: spend a challenge with a code from the caller's app.
pub fn verify_challenge(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    challenge_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    verify_challenge_as_of(graph, scope, challenge_id, payload, server_seconds()?)
}

fn verify_challenge_as_of(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    challenge_id: &str,
    payload: &Value,
    at: u64,
) -> Result<Value, StoreError> {
    let records = Records::new(graph, CHALLENGE);
    let held = own(graph, CHALLENGE, scope, 100)?;
    let Some(challenge) = held
        .iter()
        .find(|one| field(one, "challenge_id") == challenge_id)
    else {
        // another person's challenge is not there to find
        return Err(StoreError::NotFound);
    };
    // one with no moment to expire at was raised before the server kept the time, and is long past
    let expires = challenge["expires_at_unix"].as_u64().unwrap_or(0);
    if at >= expires {
        records.delete(scope, field(challenge, "id"))?;
        return Err(refused("challenge expired"));
    }
    if check(graph, scope, &text(payload, "code"), at)? == Checked::Good {
        records.delete(scope, field(challenge, "id"))?;
        return Ok(json!({"verified": true, "user_id": scope.user_id}));
    }
    // a wrong code does not spend the challenge: the caller may try again until the enrolment stops listening
    Ok(json!({"verified": false}))
}

/// `GET /health`: whether this caller is enrolled, which is all the shipped health check added up.
pub fn enrolment_status(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Value, StoreError> {
    Ok(json!({
        "status": "healthy",
        "service": "mfa-auth-service",
        "version": "2.0.0",
        "enrolled_users": if enrolment_of(graph, scope)?.is_some() { 1 } else { 0 },
    }))
}

/// `GET /backup-codes`: how many single-use codes remain on the caller's enrolment.
pub fn backup_remaining(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Value, StoreError> {
    let remaining = enrolment_of(graph, scope)?
        .map(|held| {
            held.get("backup_codes")
                .and_then(Value::as_array)
                .map(|codes| codes.len())
                .unwrap_or(0)
        })
        .unwrap_or(0);
    Ok(json!({"remaining": remaining, "total": whole(&json!({"total": BACKUP_CODES}), "total")}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;
    use vimbai_store::sqlite::SqliteGraph;

    const AT: u64 = 1_800_000_000;

    fn mine() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    /// Someone else in the same Book.
    fn theirs() -> BookScope {
        BookScope::new("user-2", "book-1")
    }

    fn enrol(graph: &impl Graph, scope: &BookScope) -> String {
        let held = setup(graph, scope, &json!({})).expect("an enrolment");
        held["secret"].as_str().expect("a secret").to_string()
    }

    fn shown(secret: &str, at: u64) -> Value {
        json!({ "code": totp::code_at(secret, at).expect("a code") })
    }

    /// Six digits the app is not showing at this moment or either side of it.
    fn wrong(secret: &str, at: u64) -> Value {
        let code = (0..10)
            .map(|digit| format!("{digit:06}"))
            .find(|code| totp::verify_at(secret, code, at, totp::DRIFT_STEPS).is_none())
            .expect("a wrong code");
        json!({ "code": code })
    }

    #[test]
    fn enrolling_gives_a_secret_a_qr_address_and_eight_codes() {
        let graph = MemoryGraph::new();
        let held = setup(&graph, &mine(), &json!({"user_id": "user-1"})).expect("an enrolment");
        let secret = held["secret"].as_str().expect("a secret");
        assert_eq!(secret.len(), 32, "twenty bytes in base32");
        assert_eq!(held["backup_codes"].as_array().map(Vec::len), Some(8));
        assert!(held["qr_uri"]
            .as_str()
            .expect("an address")
            .starts_with(&format!("otpauth://totp/Vimbai:user-1?secret={secret}")));
        // what is kept cannot be used in place of what was shown
        let kept = own(&graph, ENROLMENT, &mine(), 10).expect("held");
        for code in held["backup_codes"].as_array().expect("codes") {
            assert!(!kept[0].to_string().contains(code.as_str().expect("text")));
        }
        // enrolling again replaces rather than adds, and the old app stops working
        let old = secret.to_string();
        let new = enrol(&graph, &mine());
        assert_ne!(old, new);
        assert_eq!(own(&graph, ENROLMENT, &mine(), 10).expect("held").len(), 1);
        let answer = verify_as_of(&graph, &mine(), &shown(&old, AT), AT).expect("a check");
        assert_eq!(answer["verified"], json!(false));
        assert_eq!(
            enrolment_status(&graph, &mine()).expect("a status")["enrolled_users"],
            json!(1)
        );
    }

    #[test]
    fn mfa_is_self_service_only() {
        let graph = MemoryGraph::new();
        for refused in [
            setup(&graph, &mine(), &json!({"user_id": "user-2"})),
            verify(
                &graph,
                &mine(),
                &json!({"user_id": "user-2", "code": "123456"}),
            ),
            raise_challenge(&graph, &mine(), &json!({"user_id": "user-2"})),
        ] {
            assert!(matches!(refused, Err(StoreError::Forbidden(_))));
        }
    }

    #[test]
    fn only_the_code_the_app_shows_is_accepted_and_only_once() {
        let graph = MemoryGraph::new();
        // someone who never enrolled is told so rather than refused an unknown code
        let unenrolled =
            verify_as_of(&graph, &mine(), &json!({"code": "123456"}), AT).expect("a check");
        assert_eq!(unenrolled["verified"], json!(false));
        assert_eq!(unenrolled["message"], json!("MFA not set up for this user"));

        let secret = enrol(&graph, &mine());
        for code in [
            wrong(&secret, AT),
            json!({"code": "12345"}),
            json!({"code": "12a456"}),
        ] {
            let answer = verify_as_of(&graph, &mine(), &code, AT).expect("a check");
            assert_eq!(answer["verified"], json!(false), "{code}");
            assert_eq!(answer["message"], json!("Invalid MFA code"));
            assert!(answer.get("access_token").is_none());
        }
        let good = verify_as_of(&graph, &mine(), &shown(&secret, AT), AT).expect("a check");
        assert_eq!(good["verified"], json!(true));
        // the same code again, still inside its thirty seconds
        let again = verify_as_of(&graph, &mine(), &shown(&secret, AT), AT + 5).expect("a check");
        assert_eq!(again["verified"], json!(false));
        let next = verify_as_of(&graph, &mine(), &shown(&secret, AT + 60), AT + 60).expect("next");
        assert_eq!(next["verified"], json!(true));
    }

    #[test]
    fn a_caller_cannot_name_the_moment() {
        let graph = MemoryGraph::new();
        let secret = enrol(&graph, &mine());
        // a code from long ago, sent with the moment it was good at
        let mut old = shown(&secret, AT);
        old["now"] = json!(iso(AT));
        let answer = verify_as_of(&graph, &mine(), &old, AT + 86_400).expect("a check");
        assert_eq!(answer["verified"], json!(false));
    }

    #[test]
    fn five_wrong_codes_stop_the_checking_for_a_quarter_of_an_hour() {
        let graph = MemoryGraph::new();
        let secret = enrol(&graph, &mine());
        for _ in 0..WRONG_CODES {
            let answer = verify_as_of(&graph, &mine(), &wrong(&secret, AT), AT).expect("a check");
            assert_eq!(answer["message"], json!("Invalid MFA code"));
        }
        let until = AT + LOCK_MINUTES * 60;
        let locked = verify_as_of(&graph, &mine(), &shown(&secret, AT), AT).expect("a check");
        assert_eq!(locked["verified"], json!(false), "even the right code");
        assert_ne!(locked["message"], json!("Invalid MFA code"));
        let after = verify_as_of(&graph, &mine(), &shown(&secret, until), until).expect("a check");
        assert_eq!(after["verified"], json!(true));
    }

    #[test]
    fn two_people_in_one_book_keep_their_own_factor() {
        let graph = MemoryGraph::new();
        let first = enrol(&graph, &mine());
        let second = enrol(&graph, &theirs());
        let crossed = verify_as_of(&graph, &mine(), &shown(&second, AT), AT).expect("a check");
        assert_eq!(crossed["verified"], json!(false));
        for (scope, secret) in [(mine(), &first), (theirs(), &second)] {
            let answer = verify_as_of(&graph, &scope, &shown(secret, AT), AT).expect("a check");
            assert_eq!(answer["verified"], json!(true), "{}", scope.user_id);
        }
    }

    #[test]
    fn an_enrolment_from_before_codes_were_checked_does_not_count() {
        let graph = MemoryGraph::new();
        let secret = totp::secret();
        Records::new(&graph, ENROLMENT)
            .create(
                &mine(),
                &json!({"id": "old", "secret": secret, "backup_codes": ["A"]}),
            )
            .expect("an old enrolment");
        let answer = verify_as_of(&graph, &mine(), &shown(&secret, AT), AT).expect("a check");
        assert_eq!(answer["message"], json!("MFA not set up for this user"));
        // enrolling takes its place
        let secret = enrol(&graph, &mine());
        assert_eq!(own(&graph, ENROLMENT, &mine(), 10).expect("held").len(), 1);
        let answer = verify_as_of(&graph, &mine(), &shown(&secret, AT), AT).expect("a check");
        assert_eq!(answer["verified"], json!(true));
    }

    #[test]
    fn the_embedded_store_keeps_the_same_promises() {
        let graph = SqliteGraph::in_memory().expect("a store");
        let secret = enrol(&graph, &mine());
        enrol(&graph, &theirs());
        let code = shown(&secret, AT);
        let good = verify_as_of(&graph, &mine(), &code, AT).expect("a check");
        assert_eq!(good["verified"], json!(true));
        let again = verify_as_of(&graph, &mine(), &code, AT).expect("a check");
        assert_eq!(again["verified"], json!(false));
        // both outcomes are kept, and neither holds the code
        let attempts = own(&graph, ATTEMPT, &mine(), 10).expect("attempts");
        assert_eq!(attempts.len(), 2);
        assert!(attempts.iter().all(|one| one.get("code").is_none()));
    }

    #[test]
    fn a_challenge_lasts_five_minutes_and_is_spent_when_it_verifies() {
        let graph = MemoryGraph::new();
        let secret = enrol(&graph, &mine());
        let raised = raise_challenge_as_of(&graph, &mine(), &json!({"user_id": "user-1"}), AT)
            .expect("a challenge");
        assert_eq!(raised["expires_in_minutes"], json!(5));
        assert_eq!(raised["method"], json!("totp"));
        let id = raised["challenge_id"].as_str().expect("an id");

        // a wrong code does not spend it
        let no =
            verify_challenge_as_of(&graph, &mine(), id, &wrong(&secret, AT), AT).expect("a check");
        assert_eq!(no["verified"], json!(false));
        let yes =
            verify_challenge_as_of(&graph, &mine(), id, &shown(&secret, AT), AT).expect("a check");
        assert_eq!(yes, json!({"verified": true, "user_id": "user-1"}));
        // and once spent it is gone
        let later = AT + 60;
        assert!(matches!(
            verify_challenge_as_of(&graph, &mine(), id, &shown(&secret, later), later),
            Err(StoreError::NotFound)
        ));
        // nothing could deliver a texted code, so one is not promised
        assert!(raise_challenge(&graph, &mine(), &json!({"method": "sms"})).is_err());
    }

    #[test]
    fn an_expired_challenge_is_dropped_and_another_persons_is_missing() {
        let graph = MemoryGraph::new();
        let secret = enrol(&graph, &mine());
        let other = enrol(&graph, &theirs());
        let raised = raise_challenge_as_of(&graph, &mine(), &json!({}), AT).expect("a challenge");
        let id = raised["challenge_id"].as_str().expect("an id");
        assert!(matches!(
            verify_challenge_as_of(&graph, &theirs(), id, &shown(&other, AT), AT),
            Err(StoreError::NotFound)
        ));

        // exactly five minutes on is already too late, whatever the code
        let end = AT + 300;
        assert!(matches!(
            verify_challenge_as_of(&graph, &mine(), id, &shown(&secret, end), end),
            Err(StoreError::Invalid(_))
        ));
        // it was dropped rather than left to be tried again
        assert!(own(&graph, CHALLENGE, &mine(), 10)
            .expect("held")
            .is_empty());
        // backup codes are counted, and none are used up by merely counting them
        let counted = backup_remaining(&graph, &mine()).expect("a count");
        assert_eq!(counted, json!({"remaining": 8, "total": 8}));
    }
}
