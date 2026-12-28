# store.rs

**Contract:** TRUST5-080 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/store.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve caller-owned facade and approved default only within exact profile. Stage candidate and publish under authorized CAS.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AbacPolicyRevisionStale leaves prior rules active.

## Acceptance fixture TRUST5-080-A1

Evaluate stale revision with current rule set: protected dispatch absent, historical rendering permitted separately.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/abac/src/store.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/store.rs). Start at the pinned review anchor **struct AbacStore**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/access-control/abac/src/store.rs:9` (`pub struct AbacStore {`): Attribute store carries a rule set and a default effect as separate configuration fields.

Revision 45 source observation at 2187ba166dcc (blob 5d0f257d7a355635f296e1d8b1406ce20c19cd31): AbacStore owns rule sets per organisation.

Proposed protected behavior: Pin published effective policy revision so reads and commit cannot assume rules frozen across revocation.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Rule configuration snapshot metadata remains independent of actually supplied per-request evaluation outcomes; no decision is inferred from a configuration inventory.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/abac/src/store.rs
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

File-specific proposed acceptance (NotRun): Synthetic rule set revision X exists, and supplied decision for request Q is deny; configuration inventory does not alter Q outcome.

Proposed acceptance IDs TA04, TA08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1630 · rust/crates/platform/access-control/abac/src/store.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/store.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/store.rs.md)

Source Git blob: 5d0f257d7a355635f296e1d8b1406ce20c19cd31. Companion SHA-256: e212a067963f1dc4249302ab23234157902fb6d06d4b21d3fde8ac3741464137.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml): vimbai_abac. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct AbacStore, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/store.rs#L9)
- [fn default, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/store.rs#L17)
- [fn new, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/store.rs#L26)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: ABAC snapshot evaluation facade

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## ABAC snapshot evaluation facade

### 14.1 Document identity

**Work package** ABAC snapshot evaluation facade · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/store.rs` · **Design path** `rust/crates/platform/access-control/abac/src/store.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5d0f257d7a355635f296e1d8b1406ce20c19cd31` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** ABAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own publication and retrieval of immutable policy snapshots for the ABAC evaluator.

### 14.3 Existing implementation

AbacStore exposes rules and mutable default_effect. It delegates add, update, delete, enable and evaluation directly. Default is Deny. Health reports static service metadata plus counts.

### 14.4 Architectural design

Use scoped policy construction with mandatory revision monotonicity and an explicit legacy simulator. Gate protected policy reads on current trustworthy snapshot state.

### 14.5 Directory and file structure

store.rs owns facade composition. rule.rs validates input sets, operator.rs validates operands, and decision.rs produces restrictions.

### 14.6 File-level specifications

Propose snapshot(scope, revision), validate_change(expected, draft) and decide(snapshot, facts, budget). Immutable snapshot construction requires validated rule data, deterministic ordering and usage profile.

### 14.7 Behavioural contracts

Stage and validate the whole policy. CAS the active version under a protected transaction; on conflict discard staging. No change until persisted revision observed. Evaluation never mutates rules, default effects or underlying facts.

### 14.8 Data contracts

Scope, schema version, revision, actor and published permissions are bound independently. Record explicit no-decision behavior for legacy compatibility without opening protected operations.

### 14.9 Financial invariants

Approval effects attach obligations only. Always constrain an existing baseline permission and let the final gate validate finance and storage preconditions.

### 14.10 Error handling

Keep unavailable, stale, corrupt, missing scope and conflict errors separate. Legacy projection retains supported effect strings only.

### 14.11 Integration

Consume verified scoped inputs and pass structured restrictions through to API and identity composition. Audit is stored by the privileged action owner.

### 14.12 Migration

Create and validate new mappings beside legacy sets. Confirm old rules with permissive defaults do not silently activate protected authority. Keep previous revisions for forensic reconstruction.

### 14.13 Security and privacy

Cross-scope policy is never merged implicitly. Rule updates and evaluator use require separate scopes and evidence. Protect internal policy explanations.

### 14.14 Resource management

Cache by bounded scope/revision and evict only when revocation semantics allow. Decline on budget failure or unavailable state.

### 14.15 Implementation sequence

Lock RuleSet contract → implement snapshot facade → connect storage and authority → qualify default behavior.

### 14.16 Verification

Plan missing_scope_never_uses_other_policy_defaults, stale_expected_revision_cannot_publish, snapshot_is_immutable_after_publish and legacy_health_preserves_response.

### 14.17 Acceptance criteria

D4 requires approved role/attribute precedence and active revision contract plus verified integration ownership.

### 14.18 Outstanding decisions

Approval workflow and snapshot consumer migration are pending. No tests or freeze.
