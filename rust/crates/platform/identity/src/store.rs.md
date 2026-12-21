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
