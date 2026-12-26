# error.rs design contract

**Contract:** TRUST7-130 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/error.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Map stable public refusal categories independent from privately scoped technical diagnostics.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IdentityErrorDisclosureRestricted masks raw data. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-130-A1

Denied existing and denied nonexistent principal give equivalent public refusal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/error.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/error.rs). Start at the pinned review anchor **struct SsoError**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/identity/src/error.rs:9` (`struct SsoError {`): The platform identity module declares a dedicated request error record type.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Error presentation preserves the recorded outcome classification independent of localized text, and cannot convert a denied operation into success.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/error.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic denied request D and invalid request I have equal presentation descriptions; retain separate recorded outcome types in review.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1665 · rust/crates/platform/identity/src/error.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/error.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/error.rs.md)

Source Git blob: 432137d4e64d7ceed8762bcd8188d7a930532239. Companion SHA-256: 67736e3247e9d21a07a3bf0d07501a88db23f95eef7b239cf521f8acfbb2b0f4.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct SsoError, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/error.rs#L9)
- [fn new, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/error.rs#L17)
- [fn with_detail, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/error.rs#L21)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Identity rejection contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Identity rejection contract
Status: D2 candidate; target D4. Source blob 432137d4e64d7ceed8762bcd8188d7a930532239.
Owns stable authentication error mapping, not authorization decisions, translations or audit persistence. Existing SsoError uses MessageKey, Locale and MessageCatalogue from i18n.

### Interface
Preserve code(), status_code(), localized(), to_json() and std::error::Error compatibility. Proposed private diagnostic field replaces public arbitrary detail after consumer migration. Introduce `PublicAuthError { code: &'static str, message: String, status: u16 }` and `public_response(&self, locale: &Locale)->PublicAuthError`. Diagnostic evidence is a separate typed record with correlation ID and allowlisted reason fields, accessible only to scoped audit authority. No token, password, OTP, recovery code, raw assertion or secret in Display, Debug, public JSON or logs. Existing with_detail must sanitize or be deprecated and removed after callers migrate.

### Behaviour
Map existing MessageKey codes without renaming. Public credential failures use a uniform authentication rejection response where account enumeration is possible; preserve specific internal code in protected audit. Configuration errors visible only to authorized administrators. HTTP mapping remains 401 authentication, 403 authenticated denial, 400 malformed request/configuration where safe; infrastructure unavailability maps to 503 at runtime adapter. Never turn errors into grants. Localized text must not alter machine decisions. Public JSON retains detail/code fields for compatibility; detail contains only approved catalogue text. Escape at rendering boundary, not by concatenating untrusted diagnostic text. Bound diagnostic storage by deployment resource policy, never silently drop mandatory security evidence; affected sensitive operation fails safely when evidence cannot be persisted. No global logging, network, secrets or storage in pure error mapping. Independent organisation audit scope; offline diagnostics follow same redaction.

### Acceptance
E1 stable codes unchanged; E2 secret sentinel absent from public JSON/Display/Debug; E3 attacker-controlled issuer text cannot inject log lines; E4 unknown account and wrong password indistinguishable publicly; E5 locale changes text only; E6 unavailable audit sink cannot grant protected operation; E7 cross-Book diagnostic access denied; E8 malformed locale falls back deterministically. Verify i18n keys, all constructors, HTTP adapters and audit owner before D4. No runtime tests executed.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/error.rs.md`. This compatibility pointer defines no requirements.
