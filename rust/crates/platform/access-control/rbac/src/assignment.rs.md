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

---

## Reconciled contract: Role assignment lifecycle

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Role assignment lifecycle

### 14.1 Document identity

**Work package** Role assignment lifecycle · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/assignment.rs` · **Design path** `rust/crates/platform/access-control/rbac/src/assignment.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `fab2852f21d405a2074fa8eca41b71dddda04173` · **Review** complete

**Authority and responsible component** RBAC assignment component. Tenancy, identity and authorization policy own actor and scope proof.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own assignment key uniqueness, temporal validity, lookup and revocation evidence. Pair assignment validity with the same scoped role snapshot.

### 14.3 Existing implementation

`assign` checks known role and active duplicate tuple, then inserts by supplied ID. `is_active` depends on expiry and treats zero as unbounded. It does not check assigned-at. `revoke`, `prune_expired` and bulk revocation remove from the in-memory map. `can_delete_role` checks currently active assignments in the role's organisation.

### 14.4 Architectural design

Treat assignment changes as scoped revisioned commands. Publish a revoked tombstone/event and an updated policy revision atomically, retaining audit provenance for expired or revoked assignments.

### 14.5 Directory and file structure

Keep lifecycle checks in `assignment.rs`; role reference validation shares the same scoped policy snapshot as `role.rs`, and ordinary decision callers use `store.rs`.

### 14.6 File-level specifications

Propose `validate_assignment(command, roles, trusted_time) -> Result<ValidatedAssignment, AssignmentError>`. Creation receives a new ID and authoritative issuer, while replacement and revocation require expected revision. Query by scope, subject and requested policy revision.

### 14.7 Behavioural contracts

Active means trusted time at or after effective start, before optional expiry, and absent a recorded revocation. Require expiry later than start. Enforce same-scope user, role and delegation, unique assignment key and uniqueness of overlapping active subject/role records. A conflicting replay grants nothing.

### 14.8 Data contracts

Persist qualified role and subject keys, grantor, issued/effective times, expiry kind, status and audit revision. Preserve revocation tombstones and distinguish legacy zero from an explicitly approved unbounded grant.

### 14.9 Financial invariants

Assignment duration determines authorization eligibility only. Commit-time policy freshness remains required for financial mutation.

### 14.10 Error handling

Classify conflicting assignment key, stale revision, missing role, invalid time window, unverified grantor and expired evidence. Preserve existing assignments after failed changes and deny when snapshot loading is indeterminate.

### 14.11 Integration

Use the storage grant and common transaction patterns for authoritative changes. Identity owns stable subject identifiers. Tenancy selects scope and role policy owns which assignments can be delegated.

### 14.12 Migration

Import valid legacy assignments into typed scopes and inventory duplicate or role-mismatched rows. Preserve history and compare effective permissions before activation. Return a specific operator outcome for unreconcilable entries.

### 14.13 Security and privacy

Privilege elevation requires approval where policy mandates it, and trusted administration. Raw actor or clock fields supplied by a request never establish eligibility. Revocation watermarks fence offline evaluation.

### 14.14 Resource management

Use indexed activation and expiry queries plus configurable scan budgets. Bound historical retention by evidence policy and legal obligations while preserving audit references.

### 14.15 Implementation sequence

Pin scoped keys and expiry semantics → implement validation and changes → integrate revision publication → verify concurrent and offline evaluation.

### 14.16 Verification

Plan `assignment_key_cannot_replace_other_subject`, `assignment_role_scope_must_match`, `future_assignment_has_no_grant`, `expiry_is_exclusive`, and `concurrent_revocation_fences_authorization`.

### 14.17 Acceptance criteria

Acceptance requires revision consistency, explicit duplicate handling, and one definitive stored outcome from concurrent commands. D4 requires authorized legacy and offline migration policy.

### 14.18 Outstanding decisions

Determine which role classes may have unbounded grants and exact retention policy. No freeze or tests executed.
