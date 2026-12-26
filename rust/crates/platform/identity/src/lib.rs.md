# lib.rs design contract

**Contract:** TRUST6-121 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep Safe Rust public facade and isolate credentials, factors, sessions and configured federation. Module exports confer no operational authorization.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IdentityProfileUnsupported does not mint session. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-121-A1

An available experimental provider type cannot elevate access without admitted configuration. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/platform/identity/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/lib.rs). Start at the pinned review anchor **mod accounts**, line 27; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/identity/src/lib.rs:34` (`pub mod i18n;`): Platform identity root declares its message localization module independently of other identity modules.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Keep presentation metadata and stable identity record reference separate from any supplied permission outcome; localization must not modify the latter.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/lib.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Synthetic identity review D has denied status and two localized presentation strings; retain D identity and denial irrespective of locale.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1670 · rust/crates/platform/identity/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/lib.rs.md)

Source Git blob: 36329ebe4685e565ffd7210355b4d818d2521c36. Companion SHA-256: 5dd13f2886824469634f1875d720147c13505713a21a1b17322a7143afeac268.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod accounts, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/lib.rs#L27)
- [mod claims, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/lib.rs#L28)
- [mod clock, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/lib.rs#L29)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: lib.rs — public authentication boundary

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## lib.rs — public authentication boundary
Status D2 candidate. Source commit 0801fdb6807c99f985a6a8ace878cf9de42345c6; blob 491486e9860d51f01bded373ca28700e6c6466b7. Full file inspected.

### Existing interface
Public modules accounts, claims, clock, crypto, discovery, error, i18n, idp, jose, mfa, password, recovery, saml, session, store, totp. Test-only fixtures and tests. Reexports ParsedJwt, Identity, SamlAssertion, SessionStore, SsoStore and associated policy/verification helpers. Crate forbids unsafe code. HTTP fetching belongs to caller; enveloped SAML signatures unsupported.

### Proposed boundary
Keep parsing separate from trusted verification. ParsedJwt and SamlAssertion are untrusted syntax only. Verified evidence has private fields and no public constructor or Deserialize; only verification owners create it. Auth orchestration consumes verified evidence and returns either pending factor or committed session. Session bearer is a secret wrapper, not Debug/Serialize; explicit response adapter exposes it once. Public policy constructors validate invariants; mutable registry and session internals must not bypass authorization. Do not introduce a second token signer: reconcile accounts HS256 and JOSE with shared key authority. Preserve existing names through deprecated adapters only where semantics remain secure. All changes require actual consumer inventory before API freeze.

### Acceptance
L1 compile-fail external construction of verified evidence. L2 compile-fail deserialization into trusted evidence. L3 parsed assertion cannot issue session. L4 no public path issues access from MFA-pending token. L5 public secret types redact Debug. L6 unsupported signature algorithms fail closed. L7 existing safe consumers migrate through documented adapter. L8 crate retains forbid unsafe_code. L9 no network dependency in pure verifier. L10 tests/fixtures never exported in production.

D4 blocked by consumer inspection, exact types, compatibility matrix and test execution.


### Batch 400 — Key publication command representation

#### 14.1 Document identity

**Work package** Key publication command representation · P2 and P8 prerequisite for P9

**Status and readiness** D2 integration candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/identity/src/lib.rs` · **Design path** `rust/crates/platform/identity/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `491486e9860d51f01bded373ca28700e6c6466b7` · **Review** Identity lib module ownership, JOSE and existing sync fingerprint conventions reviewed.

**Authority and responsible component** Identity owns the protected publication command and canonical representation. The provider owns execution and durable outcomes.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Make the Batch 399 publication intent and fingerprint unambiguous. Commands bind exact profile and selected key. An approved authority must separately authorize and execute any command. Local unclaimed design.

#### 14.3 Existing implementation

The identity crate publishes account, session, and external SSO modules. It exposes no protected key publication codec. Existing command fingerprint framing in the sync v2 design provides the byte convention. The pinned JOSE code handles verification, with a separate proposed first-party profile.

#### 14.4 Architectural design

Identity creates the validated command and adapts it to a typed database publication port without introducing a reverse dependency from store to identity. The issuer never takes a request into a signing primitive. Only authority proven at execution may stage, activate, close or revoke a key. Keep verification evidence distinct from permission to publish.

#### 14.5 Directory and file structure

Use existing identity lib.rs for registration. Proposed internal key_publication.rs owns the control-plane codec, separate from JOSE token transport in jose.rs. Use the existing identity crate tests.rs for encoding and data-boundary conformance, the database lib.rs port for execution and existing SQLite and PostgreSQL test harnesses for transaction conformance.

#### 14.6 File-level specifications

Proposed `encode_publication_intent(intent: &ValidatedPublicationIntent, sink: &mut impl ByteSink) -> Result<(), PublicationEncodingError>`. Verified input carries exact deployment, profile, operation identifier, key ID, expected catalog revision, and one typed payload. Action tags and framing below are frozen only after current project review. An implementation may hash incrementally through an approved SHA-256 implementation; output equals SHA-256 of all encoded bytes. The SHA-256 primitive follows [FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final).

#### 14.7 Behavioural contracts

Encode the exact ASCII domain `vimbai.sync.key-publication.v1` then a single zero octet. Append four frames in order: deployment_id, profile_id, operation_id, kid. A frame is a four-byte unsigned big-endian byte length followed by the exact UTF-8 bytes. Then append expected catalog revision as eight-byte unsigned big-endian limited to 0..=i64::MAX, then one action byte. Payload by action:

| Byte (hex) | Action | Additional bytes in order |
|---|---|---|
| 01 | StageKey | Exactly 65 bytes canonical uncompressed validated P-256 SEC1 point, then maximum issued lifetime as u64 big-endian in 1..=i64::MAX |
| 02 | ActivateIssuerKey | Eight-byte nonnegative effective issue time |
| 03 | CloseIssuance | Eight-byte nonnegative exclusive issue cutoff, then eight-byte nonnegative exclusive verification cutoff |
| 04 | RevokeKey | Empty |

Use the same nonnegative i64 upper bound for all encoded times. Future algorithms require an approved version rather than reinterpretation of the fixed point field. Validate shape and configured limits before emitting any bytes; failed sinks cannot publish an intent. Parse one exact representation with no trailing bytes, invalid UTF-8 or unknown action. Apply exact ID validity from selected configuration and previous protected key profile. No case folding, normalization or generic JSON input fingerprint.

#### 14.8 Data contracts

Operation identity is deployment/profile/operation_id. Actor identity and writer generation are outside fingerprint, but every use must be independently authorized and audited. Bind expected revision so changing it for a retry requires a new operation if the original key was committed. The input authority binds identity of the actual writer and actor in execution, not by encoded caller strings. The length width is a protocol representation limit, with lower explicit configurable admission budgets.

#### 14.9 Financial invariants

The publication command never changes a Book, entry, balance or receipt. It only changes credential verification or issuance eligibility. Stable Book replay remains separately scoped.

#### 14.10 Error handling

Distinguish malformed encoding, unsupported version/action, invalid scope/point or budget exhaustion, and sink failure. Return neither a committed receipt nor signature on a codec failure. Redact caller-controlled ID values in diagnostics.

#### 14.11 Integration

Use Batch 397 key identification and Batch 398 live fences. The store receives the canonical command digest with typed intent from the trusted caller. The codec does not decide action validity against live state or source authority after restart.

#### 14.12 Migration

The version is new and cannot import legacy shared secrets or SSO JWK sets as first-party protected keys. Activate only after approved writer, exact profile and key state. Preserve old command version verification if a later profile changes encoding.

#### 14.13 Security and privacy

The point is public. Only approved identity code creates typed key material or authenticated publisher evidence. Keep private keys, raw bearer tokens and factor secrets out of intent and receipts. Verify capacity and point validity before any trust claim. Encoded bytes provide identity and integrity input, with authentication handled by the publisher.

#### 14.14 Resource management

Use checked frame lengths before allocation, streaming SHA-256, bounded scope fields and no unbounded list. A known command carries exactly one action. Keep key lookup scoped and avoid costly parsing after rejection.

#### 14.15 Implementation sequence

Implement isolated encoding and decoding first. Verify codec and independent golden digests. Then connect identity authority and semantic database port without adding a generic bypass.

#### 14.16 Verification

Plan publication_intent_golden_bytes, publication_codec_distinguishes_fields, publication_codec_exact_length, publication_invalid_point_refused, publication_profile_change_changes_digest and publication_sink_failure_stops_use. Use property tests for lossless exact round trips within configured budgets.

#### 14.17 Acceptance criteria

D4 applies to the isolated representation for validated v1 intents. Product integration needs exact parser limits, authorized publisher construction and passed canonicalization conformance. The underlying ES256 deployment profile is still proposed.

#### 14.18 Outstanding decisions

Identity authorization mechanism, runtime routes, protected deployment approval and custody remain open. Reference digest checks do not verify a real authorizing credential.
