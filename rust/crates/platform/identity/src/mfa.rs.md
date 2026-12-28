# mfa.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design and review history; where that says the file accepts any six
digits, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Only the code the person's authenticator app shows is accepted, one step of clock drift either way, and each code once | `only_the_code_the_app_shows_is_accepted_and_only_once` |
| The server's clock decides. `now` and `now_plus_five` in a request are ignored | `a_caller_cannot_name_the_moment` |
| Five wrong codes in a row stop checking for 15 minutes | `five_wrong_codes_stop_the_checking_for_a_quarter_of_an_hour` |
| People sharing a Book each have their own enrolment and challenges | `two_people_in_one_book_keep_their_own_factor` |
| An enrolment made before this change does not count; enrolling again replaces it | `an_enrolment_from_before_codes_were_checked_does_not_count` |
| A challenge lasts five minutes, ends exactly then, and is spent once. Only authenticator apps are supported | `a_challenge_lasts_five_minutes_and_is_spent_when_it_verifies` |

Each check writes the outcome (`MfaAttempt`, never the code) together with the enrolment, and only if the enrolment has not changed since it was
read. Two requests with the same code cannot both succeed; the loser is answered 409. That race has no test yet.

Secrets and backup codes come from the operating system's randomness. Backup codes are stored as hashes.

Not done yet:

- Backup codes are issued and counted, but no address accepts one. The account sign-in in `apps/api-server/src/identity.rs` has working recovery codes.
- The secret itself is stored unencrypted.
- Enrolling again does not ask for a code from the old app first.
- An enrolment belongs to one Book, not to the person across Books. The master wants one enrolment per person, shared with the account sign-in.

**Contract:** TRUST5-107 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/mfa.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Bind challenge to tenant, account, method, purpose, validity and single consumption; only qualified verifier produces assurance.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

FactorChallengeNotCurrent on wrong method, scope or expiry.

## Acceptance fixture TRUST5-107-A1

Two concurrent valid responses give no second elevation outcome.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/mfa.rs:31](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/mfa.rs#L31).

Observed source: Pinned source declares independent enrollment record kind, with challenge kind separately represented. A record kind alone does not establish successful possession or authentication.

Required boundary: MFA status report differentiates enrollment-reference presence, challenge lifecycle label and independently observed authentication/authority outcome; no factor values, backup codes or procedures. Historical TA11/TA12 remain NotRun.

**File-specific proposed acceptance (NotRun):** An inert enrollment report has enrollment reference and challenge/result absent. Keep enrolled-reference metadata separate from unresolved authentication, no codes, login or authority.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/mfa.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/mfa.rs). Start at the pinned review anchor **const ENROLMENT**, line 31; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 45 source observation at 2187ba166dcc (blob 7cd654d6171e426eb9322af33963c7290981b88b): Factor enrollment and challenge are recorded independently.

Proposed protected behavior: Possession decision binds current principal/session and requested action class; protect secret and raw proof from logs.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/mfa.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Proposed acceptance IDs TA11, TA12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1671 · rust/crates/platform/identity/src/mfa.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/mfa.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/mfa.rs.md)

Source Git blob: 7cd654d6171e426eb9322af33963c7290981b88b. Companion SHA-256: d2ce2acc7abfb98361ffaa31ba963eb9a92be0f90d32764b327e5c55416e2731.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const ENROLMENT, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/mfa.rs#L31)
- [const CHALLENGE, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/mfa.rs#L34)
- [const CHALLENGE_MINUTES, L37](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/mfa.rs#L37)

Local test declarations located: 5; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: mfa.rs implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## mfa.rs implementation contract
Source: rust/crates/platform/identity/src/mfa.rs; blob 7cd654d6171e426eb9322af33963c7290981b88b.
Evidence: Partial source inspection: first 12,000 of 17,528 characters, including production functions; remaining tests not inspected.

Status: D2 candidate; target D4. Pinned commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Proposed interfaces, not existing APIs. Safe Rust; no arbitrary business ceilings. Operational budgets are validated deployment policy. Identity authority is deployment-scoped; Book access is separately authorized. Database transaction capability and consumers must be verified before freeze. No secrets in logs, debug, telemetry or public DTOs. Fail closed on unavailable authority; independent deployments remain operational.
### Ownership and interfaces
One authoritative factor registry per deployment principal, not duplicated per Book. Book scope remains necessary for business operations but is not factor identity. Proposed begin_enrolment(principal, verified_session, method, context) -> Result<PendingFactor, MfaFault>; confirm_enrolment(id, proof, context) -> Result<FactorReceipt, MfaFault>; verify_challenge(id, proof, context) -> Result<VerifiedAssurance, MfaFault>. Assurance opaque, bound to principal, purpose, challenge, factor revision and expiry. Existing factor replacement requires recent strong authentication or governed recovery. No generic access token minted by MFA alone.
### State and transaction
Pending enrolment -> confirmed -> revoked; old factor remains valid until confirmation commits. Generate TOTP secret using fallible approved entropy; encrypt under deployment key with scoped associated data. Show provisioning secret once via authenticated channel. Delegate real TOTP verification to totp.rs, recovery to recovery.rs. Reject legacy shape-only verifier unconditionally in production. Challenge Pending -> Consumed/Expired/Locked; server-generated expiry with checked time; validate method, principal, purpose, revision and attempt budget. Atomically reserve matched TOTP step or recovery code, consume challenge, append audit and issue assurance. No separate read/delete success path. SMS/email only if configured delivery and assurance policy permits; store keyed code verifier, never plaintext. Per-principal and anonymous admission budgets prevent abuse without global outage. Offline TOTP uses trusted local clock and durable replay state; partitioned replicas cannot both spend same factor unless fenced.
### Migration and acceptance
Quarantine legacy unverified factors; require verified reenrolment or governed recovery, not silent MFA removal. Remove plaintext backup codes through controlled migration including backup retention handling. M1 arbitrary six digits rejected unless valid proof. M2 concurrent proof accepted once. M3 expired-at-boundary rejected. M4 missing clock fails closed. M5 cross-principal challenge denied. M6 Book switch does not create independent factor. M7 failed replacement preserves old factor. M8 entropy failure produces no enrolment. M9 storage failure produces no assurance. M10 restore cannot resurrect consumed proof. M11 unsupported delivery fails explicitly. M12 no plaintext code or secret in logs or ordinary records.
