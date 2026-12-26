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

---

## Reconciled contract: Scoped role catalogue and inheritance

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Scoped role catalogue and inheritance

### 14.1 Document identity

**Work package** Scoped role catalogue and inheritance · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/role.rs` · **Design path** `rust/crates/platform/access-control/rbac/src/role.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `98e8021bfe10ab67a4e538429bf7c1c2bf4011dd` · **Review** complete

**Authority and responsible component** RBAC catalogue owns role graph validity and provenance. The RBAC facade owns the authorization answer.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own role identity, same-scope parent relationships and effective permission derivation. Refer to the RBAC crate contract for actor provenance and publication.

### 14.3 Existing implementation

`insert` validates name and patterns but writes the role and embedded parents immediately. `set_parents` checks existence and reachability, and `lineage` uses a stack with a linear visited collection. `effective_permissions` traverses by that order and assumes pattern validation holds. Deletion removes an ID directly.

### 14.4 Architectural design

Validate the draft graph before atomic publication. Use scope-specific keyed data with forward and reverse edges and validated permission-pattern objects. Stage create, replace and delete as distinct commands. Effective provenance uses stable shortest paths and records all explicit denies that apply.

### 14.5 Directory and file structure

Keep graph code in `role.rs`, declared pattern grammar in `permission.rs`, assignment lookup in `assignment.rs`, and decision/envelope in `store.rs`.

### 14.6 File-level specifications

Propose `apply(&self, change: RoleChange, expected: PolicyRevision, budget: &GraphBudget) -> Result<RoleSnapshot, RoleError>` and `lineage(&self, root: &RoleKey, budget: &GraphBudget) -> Result<Lineage, RoleError>`. Wrap keys in validated scope types and expose read-only views.

### 14.7 Behavioural contracts

Reject missing parents, cycles, duplicate IDs and parents, self-edges and scope changes. Check incoming lineage references and active assignment revisions before removal. A prepared mutation cannot publish when a later change has advanced its base revision. Compute deterministic BFS ancestry and separate grants and denies.

### 14.8 Data contracts

Store canonical keys, stable normalized name, typed patterns, parent set, built-in status, audit revision and identity provenance. Preserve case rules according to approved legacy namespace migration. Explanations list canonical role IDs with shortest depth and use visible names only.

### 14.9 Financial invariants

A role graph is authorization evidence. Storage and ledger policy still independently enforce scope, valid posting and revision checks.

### 14.10 Error handling

Return typed cycle, missing reference, stale revision, invalid/duplicate pattern, conflict and budget failure. Keep graph/policy publication atomic on error. Report offending reference to scoped administrators only.

### 14.11 Integration

Read assignment reverse dependencies using a coherent policy snapshot. Replace raw `RoleCatalogue` mutations in the facade after its API consumers are migrated. Publish the revision with the process authority's audit commit.

### 14.12 Migration

Compile legacy roles. Decode any accepted prefixed deny form once and retain explicit allow/deny semantics. Reject or track invalid historical edges without publishing them. Rehearse rollback with revocation history intact.

### 14.13 Security and privacy

No implicit cross-scope parent or caller-controlled built-in status. Role replacement and delegation use separate authorized operations. Keep compiled role snapshots immutable and redacted for non-admin users.

### 14.14 Resource management

Use indexed lookups and O(V+E) traversals within an explicit work budget. No arbitrary hierarchy depth. Deny on incomplete evaluation. Canonical comparators do not depend on insertion order.

### 14.15 Implementation sequence

Establish typed keys/patterns → validate and stage graph changes → implement lineage and effective projection → integrate atomic policy versions.

### 14.16 Verification

Plan `inherited_roles_must_share_scope`, `insert_preserves_acyclic_graph`, `lineage_has_stable_shortest_depth`, `referenced_role_cannot_be_deleted`, and property-generated DAGs with injected rejected edges.

### 14.17 Acceptance criteria

Acceptance requires no malformed snapshot to publish, stable explanation ordering and explicit deny dominance. D4 requires reconciled identity role migration, approved scoped changes and precise parser rules.

### 14.18 Outstanding decisions

Confirm namespace rules and handling of legacy mixed-format patterns. Freeze requires concurrent publication/revocation evidence. Tests have not been executed.
