# permission.rs

**Contract:** TRUST5-082 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/permission.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve legacy parser; qualified action and resource use registered vocabulary and admitted alias/wildcard mappings at exact revision.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

PermissionUnknown supplies no match under qualified path.

## Acceptance fixture TRUST5-082-A1

Unregistered operation matches broad parser syntax but emits no positive permission evidence.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/rbac/src/permission.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/permission.rs). Start at the pinned review anchor **struct Permission**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/access-control/rbac/src/permission.rs:12` (`pub struct Permission {`): Permission descriptor carries the resource and action names as distinct fields.

Revision 74 source evidence: Pinned source rust/crates/platform/access-control/rbac/src/permission.rs (blob 7855b827b159f771e2caa6e28a8af5136387b436): The pinned RBAC design preserves resource:action syntax and specifies explicit control for wildcard expansion.

Required behavior: Keep legacy matching compatibility, while new sensitive actions cannot qualify under implicit wildcard activation.

Revision 45 source observation at 2187ba166dcc (blob 7855b827b159f771e2caa6e28a8af5136387b436): Permission module owns RBAC permission shape, not membership.

Proposed protected behavior: Bind resource kind and action explicitly and deny unknown protected semantics without default wildcard.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: A declared resource/action reference remains separate from an independently supplied permission decision and cannot be reported as a grant merely because it exists.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/rbac/src/permission.rs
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

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic descriptor Q is present with independent denied outcome D; administrative view retains Q and D, no actual permission grant inferred.

Proposed acceptance IDs TA04, TA08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.

IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed. IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.


---

[Original pinned companion retained verbatim above.]

---

# F1635 · rust/crates/platform/access-control/rbac/src/permission.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/permission.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/permission.rs.md)

Source Git blob: 7855b827b159f771e2caa6e28a8af5136387b436. Companion SHA-256: bdf558e5cef9744cf63e83fb1099519f25c52419719b3e39bfdddc6cfd11c154.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/Cargo.toml): vimbai_rbac. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Permission, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/permission.rs#L12)
- [fn new, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/permission.rs#L18)
- [fn parse, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/permission.rs#L26)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/access-control/rbac/src/permission.rs (blob 7855b827b159f771e2caa6e28a8af5136387b436): The pinned RBAC design preserves resource:action syntax and specifies explicit control for wildcard expansion.

Proposed: Keep legacy matching compatibility, while new sensitive actions cannot qualify under implicit wildcard activation.

Acceptance: IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed. IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.
