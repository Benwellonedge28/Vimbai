# assignment.rs

**Contract:** TRUST5-081 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/assignment.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve compat assignment, organisation, role and expiry fields; qualify current scope and revision before active evidence. Convert sentinel zero only through explicit legacy mapping.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AssignmentScopeMismatch refuses qualified grant and preserves revision.

## Acceptance fixture TRUST5-081-A1

Foreign role at same ID is refused; assignment is valid before but not at expiry.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/rbac/src/assignment.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/assignment.rs). Start at the pinned review anchor **struct Assignment**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/access-control/rbac/src/assignment.rs:9` (`pub struct Assignment {`): Assignment contains distinct assignment identity, organization, role and recorded assignment times.

Revision 74 source evidence: Pinned source rust/crates/platform/access-control/rbac/src/assignment.rs (blob fab2852f21d405a2074fa8eca41b71dddda04173): The pinned RBAC crate exposes assignment separately from role and permission logic.

Required behavior: Use exact subject/role/scope revision with qualified mutation authority; retries reconcile original request.

Revision 45 source observation at 2187ba166dcc (blob fab2852f21d405a2074fa8eca41b71dddda04173): Assignment includes role holder, organisation and lifetime.

Proposed protected behavior: Resolve exact scope and effective half-open interval and fence revoked grants; retain audit identity.

Revision 21, source observation at 2187ba166dcc (Git blob fab2852f21d405a2074fa8eca41b71dddda04173): The assignment store supports exact activation, revocation and expiry bookkeeping.

Proposed protected behavior: Same-organization role assignment is necessary but not sufficient for protected Book access. For a protected mutation use trusted evaluation instant, exact principal and scope, assignment generation and explicit expiry; revoke at the owner and invalidate outstanding derived caches independently.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Preserve original assignment record and role reference independently of a later role label or supplied access decision; a listing is not a permission certificate.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/rbac/src/assignment.rs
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

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Protected representation: Keep immutable assignment ID and before/after revisions; never treat a pruned legacy assignment as recent authorization.

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic role assignment A points to role R, then R display name changes; historic A retains its role reference while an independent denied decision remains denied.

Proposed acceptance IDs TA01, TA05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT02, BT04, BT16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.

IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence. IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk. IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.


---

[Original pinned companion retained verbatim above.]

---

# F1633 · rust/crates/platform/access-control/rbac/src/assignment.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/assignment.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/assignment.rs.md)

Source Git blob: fab2852f21d405a2074fa8eca41b71dddda04173. Companion SHA-256: a97f55f620e9e814fcec4484bcb86154119d7b194a33bc261ef1479871dfc87e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/Cargo.toml): vimbai_rbac. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Assignment, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/assignment.rs#L9)
- [fn is_active, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/assignment.rs#L21)
- [struct AssignmentStore, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/assignment.rs#L27)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/access-control/rbac/src/assignment.rs (blob fab2852f21d405a2074fa8eca41b71dddda04173): The pinned RBAC crate exposes assignment separately from role and permission logic.

Proposed: Use exact subject/role/scope revision with qualified mutation authority; retries reconcile original request.

Acceptance: IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence. IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk. IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.
