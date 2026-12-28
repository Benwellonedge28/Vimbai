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

---

## Reconciled contract: RBAC evaluator and compatibility facade

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## RBAC evaluator and compatibility facade

### 14.1 Document identity

**Work package** RBAC evaluator and compatibility facade · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/store.rs` · **Design path** `rust/crates/platform/access-control/rbac/src/store.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `6c7c2c5fa94c4ece14b425c0ff071dcfbf299076` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** RBAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Coordinate validated role and assignment evidence and produce baseline permission decisions with stable provenance.

### 14.3 Existing implementation

RbacStore owns public mutable catalogue and assignments. check returns malformed/no-assignment/explicit-denial/no-grant or grants from the first matching traversal. effective_permissions and health expose separate views. No production direct consumer outside this crate is declared in the lockfile.

### 14.4 Architectural design

Use one immutable policy snapshot per decision and keep compatibility JSON projection out of enforcement. Publish a new snapshot only after validated changes commit with authoritative scope and revision.

### 14.5 Directory and file structure

store.rs owns evaluator and projection. permission.rs owns syntax. role.rs owns a validated graph. assignment.rs owns active assignment criteria.

### 14.6 File-level specifications

Propose evaluate(snapshot, subject, permission, trusted_time, budget) returning Deny, NoGrant or Grant plus bounded stable evidence. Snapshot owns scope and revision. Query returns typed statuses. Existing check retains its legacy shape while mapped consumers migrate.

### 14.7 Behavioural contracts

Check exact snapshot scope, collect active assignments, resolve same-scope ancestry, return Deny if any applicable deny matches, else Grant on a match, else NoGrant. Declare explanation order by shortest depth then role ID. Receipts persist caller-facing grant effects only under independent API authorization.

### 14.8 Data contracts

Decision evidence contains policy revision, role/assignment keys and evaluation time. Do not serialize trust-bearing types from arbitrary JSON.

### 14.9 Financial invariants

Baseline grants are prerequisites only. Domain period and ledger rules and scoped receipt apply independently.

### 14.10 Error handling

Return Indeterminate for unavailable/corrupt inputs and keep authorization closed. Legacy string reasons are presentation only.

### 14.11 Integration

Identity permissions_for currently supplies a separate legacy projection. Preserve compatibility while preparing a mapping and validating with tenancy and API consumers. No database dependency required for pure evaluation.

### 14.12 Migration

Validate old assignments and role definitions in shadow. Inventory rights changes and have them reviewed before activation.

### 14.13 Security and privacy

Expose bounded explanations to scoped authorized callers. A token claim, deprecated user display result, or mutable catalogue does not supply live authority.

### 14.14 Resource management

Validate and charge graph traversal work. Keep immutable snapshots reusable with configured cache and eviction budgets.

### 14.15 Implementation sequence

Land strict parser → role/assignment snapshot → facade evaluator → approved mapping and API enforcement.

### 14.16 Verification

Plan explicit_deny_precedes_every_grant, explanation_tie_is_stable, corrupt_snapshot_is_indeterminate and legacy_json_retains_expected_shape.

### 14.17 Acceptance criteria

D4 requires a concrete snapshot interface, stable key types and approved adoption mapping. Evaluate and expose no usable grant for stale or ambiguous evidence.

### 14.18 Outstanding decisions

Role namespace and role-policy mapping await integration. No tests or freeze.
