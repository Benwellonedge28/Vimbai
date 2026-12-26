# store.rs

**Contract:** TRUST5-109 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/store.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Expose scoped versioned compare-and-set with explicit durable or volatile profile. Outages are separate from absence.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

IdentityStoreUnavailable cannot report durable success.

## Acceptance fixture TRUST5-109-A1

Simulate CAS conflict and restart; old session cannot overwrite revocation.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Bind recovery of federated auth to stable operation

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2fec738e98efd2c7b29dc6409ee8a779a388fbd1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity store owns provider mapping and audited session outcome.

**Typed input and preconditions:** ProviderId, PrincipalKey, AuthRequestId, new session epoch and audit evidence..

**Required result:** Resolve only same authorized operation outcome; new authentication follows approved provider and user mapping instead of implicit inheritance.

**Failure/no-effect boundary:** Unknown provider or collided mapping refuses. An ambiguous outcome cannot create a duplicate session.

**Acceptance cases (NotRun):**

- B105-23-A: Reauth for approved provider persists one scoped outcome and audit record.
- B105-23-B: Two equal display labels across unrelated providers do not merge authorities.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/store.rs:44](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/store.rs#L44).

Observed source: Pinned source declares authentication-outcome representation distinct from request and provider configuration.

Required boundary: Authentication-result report retains only generic outcome category, opaque reference edition and independently qualified identity/session state; no credential content, provider operation or inference from attempts. Historical TA01/TA11 remain NotRun.

**File-specific proposed acceptance (NotRun):** A fabricated authentication-attempt report has result absent and no session reference. Keep unknown/refused as separately reported, no session created or access.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/store.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/store.rs). Start at the pinned review anchor **enum Credential**, line 15; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 45 source observation at 2187ba166dcc (blob 2fec738e98efd2c7b29dc6409ee8a779a388fbd1): SsoStore owns authentication requests/outcomes and provider registration.

Proposed protected behavior: Validate verified principal and tenant before establishing context; only downstream authority can grant scope.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/store.rs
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

Proposed acceptance IDs TA01, TA11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1677 · rust/crates/platform/identity/src/store.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/store.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/store.rs.md)

Source Git blob: 2fec738e98efd2c7b29dc6409ee8a779a388fbd1. Companion SHA-256: 9d5e6fc3bd44715a1b373015449553418e78c3441c94a42f5a32a6689fa3766b.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [enum Credential, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/store.rs#L15)
- [struct AuthRequest, L30](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/store.rs#L30)
- [struct AuthOutcome, L44](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/store.rs#L44)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Authentication orchestration and persistence contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Authentication orchestration and persistence contract
Source: `rust/crates/platform/identity/src/store.rs`, blob `2fec738e98efd2c7b29dc6409ee8a779a388fbd1`.

### Authority and integration
Local draft, D2 candidate; target D4. Source commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Follow identity, zero-trust, threat modelling and coverage contracts. Safe Rust only for new first-party Rust code. Proposed names below are not existing APIs. Resolve shared types, nested instructions, consumers and storage adapters before D4. No central service required. No arbitrary business ceilings; validated operational budgets must fail closed, not silently truncate. Public errors use stable redacted codes; protected diagnostics contain correlation identifiers, never credentials. No financial posting authority belongs here.

### Ownership and interfaces
Own orchestration, not cryptographic primitives or physical database. Replace public mutable registry/sessions with private dependencies. Proposed `begin_login(scope, provider, flow, trusted_context) -> Result<LoginChallenge, AuthFault>`; `complete_login(challenge_id, credential, trusted_context) -> Result<AuthOutcome, AuthFault>`; `validate_session(scope, bearer, trusted_context) -> Result<VerifiedSession, AuthFault>`. TrustedContext constructed only by runtime from clock, entropy and validated transport evidence; request DTO cannot supply time, entropy, expected nonce or trusted address. Credential variants distinguish OIDC ID token, access token (separate profile), standard SAML and explicitly enabled legacy detached SAML. No interchangeable token purposes. AuthOutcome secret wrapper is non-clone where practical, non-Debug, serialized only at authenticated response boundary.

### Persistence port and invariants
Proposed AuthRepository transaction port exposes scoped provider snapshot, challenge lookup, compare-and-consume challenge, assertion replay reservation, principal mapping, session issuance and durable audit outbox. Implement adapters only after actual database interfaces inspected. Unique keys: (organisation, provider_id, challenge_id), (organisation, issuer, assertion_id), scoped principal mapping and token verifier. Store challenge digest, expected nonce/request ID, recipient, flow, expiry, revision and state Pending/Consumed/Expired. State transitions monotonic. Replay retention covers maximum accepted credential lifetime plus leeway. Provider revision and authorization epoch checked at commit. In-memory adapter restricted to tests or explicitly ephemeral local profile; restart invalidates all its sessions and challenges.

### Authentication algorithm
1. Authorize provider administration separately; login resolves exact scoped enabled provider snapshot. Generate challenge from trusted entropy and persist before returning. Bind redirect/recipient, flow, expected nonce or SAML request ID to server state.
2. Load challenge and validate expiry, scope, purpose and revision. Verify credential using JOSE/claims or SAML verified-evidence contract; no public unverified mapping. For SAML compare signed InResponseTo and recipient to stored challenge, not request string length. Reject unsupported XML signature profile. Map external principal through stable issuer/subject identity; roles only via explicit local mapping.
3. Apply MFA/assurance policy; no session until required factors satisfied. In transaction recheck challenge, provider revision, principal state and replay uniqueness; consume challenge, reserve replay, issue session and append audit outbox together. Commit before returning success. Concurrent attempts have one winner; storage failure returns no bearer. Failed attempts record redacted evidence separately under bounded abuse controls.
4. Session validation resolves session's own scope and provider, rejects mismatches and missing policy; never unwrap_or_default. Delegate session lifecycle to session contract. Revocation requires scoped authority; no global user-id-only method.

### Failure handling and integration
No network fetch inside commit transaction; discovery/key refresh occurs before verification under approved endpoint policy. Stale key snapshots obey explicit freshness and revocation policy. Offline login allowed only for locally verifiable credentials and available local authoritative state; no federation fallback on failure. Partition resource budgets and rate limiting by deployment/organisation/principal, with bounded anonymous admission. Health reports actual dependency readiness, not unconditional healthy; no cross-tenant counts to unprivileged callers. Version from build metadata. Wire adapters retain compatible success fields during migration but never expose secrets in logs or URL. Outbox delivery idempotent by event ID; retry with bounded backoff and durable checkpoint. Restore requires replay and revocation watermark reconciliation or invalidate affected challenges/sessions. No automatic financial transaction follows authentication.

### Acceptance criteria
- A01: caller-provided time/entropy/nonce cannot override trusted context.
- A02: wrong organisation/provider/challenge binding denies.
- A03: SAML signed response ID mismatch denies regardless of string length.
- A04: two concurrent completions consume one challenge exactly once.
- A05: repeated assertion ID rejected across challenges within validity.
- A06: provider disabled between verification and commit denies issuance.
- A07: missing MFA assurance produces no session.
- A08: injected persistence failure returns no bearer and no partial commit.
- A09: crash after commit preserves replay state and audit outbox.
- A10: invalid provider never falls back to default session policy.
- A11: tenant-specific storage outage does not disable unrelated independent deployments.
- A12: health and diagnostics reveal no credential or unauthorized tenant metadata.

### D4 blockers
Inspect accounts, MFA, recovery, crate exports, actual API/local-runtime consumers, database transaction capabilities and nested instructions. Reconcile canonical types and migration of all public signatures; add executable conformance fixtures before freeze. These contracts specify desired behavior, not verified runtime guarantees.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/store.rs.md`. This compatibility pointer defines no requirements.
