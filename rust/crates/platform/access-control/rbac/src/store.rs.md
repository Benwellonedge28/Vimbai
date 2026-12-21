# store.rs

**Contract:** TRUST5-084 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/store.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Retain existing RbacStore projection without treating it as final Security decision. Read roles and assignments under one scoped revision.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

RbacEvidenceIncomplete refuses qualified grant.

## Acceptance fixture TRUST5-084-A1

Actor with multiple Books sees applicable scope only and legacy projection cannot dispatch effect.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/rbac/src/store.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/store.rs). Start at the pinned review anchor **struct Decision**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/access-control/rbac/src/store.rs:10` (`pub struct Decision {`): Role-based access store defines a decision record separate from role and assignment storage.

Revision 45 source observation at 2187ba166dcc (blob 11794e86398d3b33e50a90d88e5ad60df8ba4e18): RbacStore combines role assignment and decision support.

Proposed protected behavior: Compute from pinned assignment and role revisions; no grant derived from authentication alone.

Revision 21, source observation at 2187ba166dcc (Git blob 11794e86398d3b33e50a90d88e5ad60df8ba4e18): check_scoped validates a complete same-organization role hierarchy and can return no decision.

Proposed protected behavior: Treat missing hierarchy as Indeterminate, not empty grants or inherited approval. Recheck the role graph generation when a protected owner action commits. Preserve role precedence and retain legacy checks without promoting their result to an admission receipt.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Decision history retains the original recorded outcome and cited role reference independently of current role listing metadata.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/rbac/src/store.rs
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

Protected representation: Protected decision binds role graph cut, evaluation instant, scope and permission, with explicit denial or unresolved outcome.

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic historic decision D references role R and later supplied outcome is denied; display both outcomes without treating role presence as current allow.

Proposed acceptance IDs TA05, TA08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT04, BT16, BT17 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1637 · rust/crates/platform/access-control/rbac/src/store.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/store.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/store.rs.md)

Source Git blob: 11794e86398d3b33e50a90d88e5ad60df8ba4e18. Companion SHA-256: 4de3b16697759a1cc2902a101112719f26e24c07665c5cceee64434d7c66cb43.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/Cargo.toml): vimbai_rbac. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Decision, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/store.rs#L10)
- [fn to_json, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/store.rs#L19)
- [struct RbacStore, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/store.rs#L31)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
