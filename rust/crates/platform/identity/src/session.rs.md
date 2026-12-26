# session.rs design contract

**Contract:** TRUST6-123 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/session.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve scoped expiration, rotation and audit; in-memory observation distinct from durable revocation.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SessionGenerationStale cannot qualify. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-123-A1

Advance clock and rotate; previous token denied and original outcome retained. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Preserve session timing and end reason

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `70f9c11d6ffa02ad8438b25a28f34e837a110852`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity owns absolute/idle timing and end state.

**Typed input and preconditions:** SessionId, PrincipalId, absolute deadline, idle last-activity and deadline, terminal reason and policy epoch..

**Required result:** Copy timing and end history exactly for retained references; end state remains terminal. Accelerated expiration is recorded separately, not an edit of the source record.

**Failure/no-effect boundary:** Restart or restore never resets a deadline; active session issuance follows reauth contract.

**Acceptance cases (NotRun):**

- B105-21-A: Previously expired session retains original deadline and reason.
- B105-21-B: Originally unexpired reference remains archival, with no new active session from copying.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/session.rs:97](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/session.rs#L97).

Observed source: Pinned source declares session audit-event categories separate from session state and actual runtime outcome.

Required boundary: Session audit report distinguishes historical event category, originally referenced session identity and independently supplied current validity. A recorded event does not reinstate session or grant access. Historical TA04/TA11 remain NotRun.

**File-specific proposed acceptance (NotRun):** A fictional audit-summary record has expired/revoked-category marker and unknown present status; preserve historical record and unknown current authorization. No live session access or change.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/session.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/session.rs). Start at the pinned review anchor **const MICROS_PER_MINUTE**, line 12; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 74 source evidence: Pinned source rust/crates/platform/identity/src/session.rs (blob 70f9c11d6ffa02ad8438b25a28f34e837a110852): Session APIs expose open, validate, revoke, revoke_all and prune; the pinned master notes previous lifecycle and rotation support.

Required behavior: Preserve existing session compatibility while qualified protected decisions bind current account status and revocation evidence.

Revision 45 source observation at 2187ba166dcc (blob 70f9c11d6ffa02ad8438b25a28f34e837a110852): Module models absolute/idle lifetime and audit outcomes.

Proposed protected behavior: Define authority time cutoff and preserve cause of revocation without keeping credential bytes in evidence.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/session.rs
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

Proposed acceptance IDs TA04, TA11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.

IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history. IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.


---




---

## F1676 · rust/crates/platform/identity/src/session.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/session.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/session.rs.md)

Source Git blob: 70f9c11d6ffa02ad8438b25a28f34e837a110852. Companion SHA-256: 5019e2dac8b1f445ca4cc8cea01686069fa16a34ab2b3cc1bf012222977adf3c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const MICROS_PER_MINUTE, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/session.rs#L12)
- [struct SessionPolicy, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/session.rs#L15)
- [fn default, L30](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/session.rs#L30)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


#### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/identity/src/session.rs (blob 70f9c11d6ffa02ad8438b25a28f34e837a110852): Session APIs expose open, validate, revoke, revoke_all and prune; the pinned master notes previous lifecycle and rotation support.

Proposed: Preserve existing session compatibility while qualified protected decisions bind current account status and revocation evidence.

Acceptance: IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history. IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.

---

## Reconciled contract: Session lifecycle implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Session lifecycle implementation contract
Source: `rust/crates/platform/identity/src/session.rs`, blob `70f9c11d6ffa02ad8438b25a28f34e837a110852`.

### Authority and integration
Local draft, D2 candidate; target D4. Source commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Follow identity, zero-trust, threat modelling and coverage contracts. Safe Rust only for new first-party Rust code. Proposed names below are not existing APIs. Resolve shared types, nested instructions, consumers and storage adapters before D4. No central service required. No arbitrary business ceilings; validated operational budgets must fail closed, not silently truncate. Public errors use stable redacted codes; protected diagnostics contain correlation identifiers, never credentials. No financial posting authority belongs here.

### Ownership and data model
Own session lifecycle, expiry, rotation and revocation semantics; not provider registration, credential verification, RBAC, or physical persistence. Replace public bearer-bearing Session with a private record and redacted projection. Proposed SessionKey = (deployment, organisation, session_id); PrincipalKey = (organisation, issuer/provider stable ID, subject). SessionRecord holds principal, provider revision, authorization epoch, credential assurance, token verifier, generation, creation/last-use/absolute/idle timestamps, binding policy and state. Secret token returned only at issuance/rotation through a non-Debug wrapper. Persist keyed digest with key version, never raw bearer or rotated_from bearer. Use entropy provider from crypto contract; independent random token of at least 256 bits. Key rotation supports explicit verifier key versions until expiration or revocation.

### Interfaces and state machine
Proposed `open(verified: VerifiedIdentity, policy: ValidatedSessionPolicy, ctx: TrustedContext) -> Result<IssuedSession, SessionFault>`; `validate(scope: SessionScope, bearer: SecretToken, ctx: TrustedContext) -> Result<ValidatedSession, SessionFault>`; `revoke(scope, session_id, expected_revision, authority) -> Result<RevocationReceipt, SessionFault>`. Actual type paths pending integration. States Active -> Revoked/Expired/Evicted; terminal states never reactivate. Rotation advances generation within Active. A policy update or revocation epoch mismatch requires revalidation or reauthentication; never trust stale roles as authorization. Validate positive TTLs, idle <= absolute, checked additions; zero session cap means explicit Unlimited variant, not sentinel. Expiry is exclusive. Clock rollback beyond configured tolerance denies sensitive validation until trusted time recovered.

### Transaction algorithm
1. Resolve scoped provider and principal, verify current revision and revocation epoch. Missing/disabled provider denies.
2. Obtain trusted time, validate binding (missing required evidence denies), compare verifier and generation; check both expiry boundaries.
3. Under serializable transaction or equivalent CAS, recheck all security revisions. For issuance, prune expired sessions and enforce scoped cap using stable order (created_at, session_id). For rotation, generate fresh token, reserve unique verifier, update generation and idle deadline capped at absolute deadline; retire prior verifier in same commit. Collision or entropy failure aborts without eviction or partial rotation.
4. Commit state and durable audit outbox atomically before returning bearer. Concurrent rotation permits only one winner. Lost response requires reauthentication, not reuse of retired token. Prefer explicit refresh rotation rather than per-request rotation for concurrent clients; compatibility migration requires client audit.
5. Revoke by scoped ID or principal epoch; bulk revocation is logically immediate even if physical cleanup is paginated. Prune with cursor and budget, audit terminal transitions. Never silently drop audit evidence when memory is full.

### Isolation, recovery and migration
Partition storage and work quotas by organisation. Offline sessions are local to the issuing authority and policy expiry; no cross-node acceptance without explicit federation. Restoring an old snapshot must not resurrect revoked tokens: reconcile trusted revocation watermark or invalidate all restored sessions and require login. Migrate legacy in-memory sessions by reauthentication rather than persisting plaintext. Keep legacy response fields only in explicit wire adapter, remove token enumeration and URL token transport. Address binding uses trusted proxy context, not arbitrary headers; IP is supplementary evidence, not identity. Audit retention is deployment policy with protected export and legal holds; audit failure blocks security mutations.

### Acceptance criteria
- S01: same subject in two organisations cannot evict or revoke the other.
- S02: disabled or missing provider denies existing session validation.
- S03: missing required address denies; spoofed forwarded header cannot satisfy binding.
- S04: expiry equality denies; overflow and invalid TTL return typed errors.
- S05: concurrent rotation yields one winner; old token never validates again.
- S06: injected token collision leaves existing records intact.
- S07: entropy failure before commit leaves no eviction or session mutation.
- S08: crash before/after commit preserves state/outbox atomicity.
- S09: restored stale snapshot cannot revive revoked credentials.
- S10: logs, Debug, persistence and audit contain no raw bearer.
- S11: cap enforcement deterministic under concurrent issuance.
- S12: offline expiry and revocation watermark failure deny rather than extend trust.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/session.rs.md`. This compatibility pointer defines no requirements.
