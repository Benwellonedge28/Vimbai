# role.rs

**Contract:** TRUST5-083 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/role.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Validate role hierarchy, current scope, no cycles, budget and deduplicated contributions under exact graph revision.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

InvalidRoleHierarchy leaves current graph unchanged.

## Acceptance fixture TRUST5-083-A1

Diamond inheritance contributes once; activating cyclic candidate fails.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/rbac/src/role.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/role.rs). Start at the pinned review anchor **struct Role**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/access-control/rbac/src/role.rs:9` (`pub struct Role {`): Role record declares identity, organization, name and description separately from policy metadata.

Revision 45 source observation at 2187ba166dcc (blob b165309f883f2e2fc4685a5e8242117264336b50): RoleCatalogue resolves inherited permissions.

Proposed protected behavior: Validate complete allowed graph and reject cycle or unresolved reference before activation; don't fall back to global permissions.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Administrative role catalog retains exact role identity and originating organization when display names collide; no permission decision can arise from a title.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/rbac/src/role.rs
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

File-specific proposed acceptance (NotRun): Synthetic roles R1 and R2 both named Reviewer in different organization fixtures; catalog retains distinct identities and does not imply equivalent authority.

Proposed acceptance IDs TA05, TA08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1636 · rust/crates/platform/access-control/rbac/src/role.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/role.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/role.rs.md)

Source Git blob: b165309f883f2e2fc4685a5e8242117264336b50. Companion SHA-256: 42e39e0abd6fae8dacb75a2149d749afd4bc66df0d0fcc75c09d1b556a778b27.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/Cargo.toml): vimbai_rbac. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Role, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/role.rs#L9)
- [fn new, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/role.rs#L25)
- [fn with_description, L39](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/role.rs#L39)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
