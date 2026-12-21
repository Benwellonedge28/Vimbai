# claims.rs

**Contract:** TRUST5-104 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/claims.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Validate mandatory typed issuer, audience, subject and time claims from verified tokens before mapping to principal scope.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

RequiredClaimInvalid denies duplicates and wrong types.

## Acceptance fixture TRUST5-104-A1

Duplicate required claim creates no local session.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Map federation by issuer and subject

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c0f58670583816fc347bc4f043481436e6b6b823`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity owns approved mapping independent from transport input.

**Typed input and preconditions:** ProviderId, verified issuer/audience/subject, ClaimsPolicyRevision, BookScope at authorization stage..

**Required result:** Use one stable principal from provider-qualified mapping, then independently resolve supported authority.

**Failure/no-effect boundary:** No email-only merge, stale policy or unverified assertions qualify.

**Acceptance cases (NotRun):**

- B105-19-A: Verified same issuer and subject requalify canonical principal under unchanged mapping.
- B105-19-B: Same email from a different provider remains distinct or unresolved.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/claims.rs:13](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/claims.rs#L13).

Observed source: Pinned source declares claim-mapping policy representation separately from verification and Identity mapping outcome.

Required boundary: Claim-evidence summary retains opaque issuer/subject reference and mapping-policy edition separately from independently reported verified identity and current scope status. Missing mapping is unresolved, not local account/session permission.

**File-specific proposed acceptance (NotRun):** Two fabricated claim descriptors share subject display label but issuer references differ; one mapping outcome absent. Keep separate and unresolved without inspecting credentials, mapping real identities or granting access. Historical TA11 and TA12 remain NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/claims.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs). Start at the pinned review anchor **struct ClaimsPolicy**, line 13; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 45 source observation at 2187ba166dcc (blob c0f58670583816fc347bc4f043481436e6b6b823): Module separates claims verification and mapping.

Proposed protected behavior: Bind verified issuer/subject to stable principal and purpose; unmapped input does not receive default account privileges.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/claims.rs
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

## F1660 · rust/crates/platform/identity/src/claims.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs.md)

Source Git blob: c0f58670583816fc347bc4f043481436e6b6b823. Companion SHA-256: 7066fcf38a3a049bf98b2e2da69cc7980de77b921e714c692bb0bdae9c1763cd.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct ClaimsPolicy, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs#L13)
- [struct Identity, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs#L31)
- [fn string_claim, L43](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs#L43)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
