# rule.rs

**Contract:** TRUST5-079 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/rule.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Validate rule identity, scope, typed condition and expected revision; preserve approval obligation in projected outcome.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AbacRuleInvalid prevents activation and keeps current policy.

## Acceptance fixture TRUST5-079-A1

Switch organisation in staged update and verify original version stays active.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/abac/src/rule.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/rule.rs). Start at the pinned review anchor **enum Effect**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/access-control/abac/src/rule.rs:11` (`pub enum Effect {`): The rule type defines its effect labels as a dedicated enum rather than generic status text.

Revision 45 source observation at 2187ba166dcc (blob 94d1dbad74e35408d3a69ddaf9fb77aab795f1c4): Rule definitions are separate from evaluation.

Proposed protected behavior: Validate supported attributes and comparison types before publishing immutable policy revision.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Versioned rule metadata preserves the declared effect identity independently of a supplied evaluation outcome; a listed rule is not an evaluated decision.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/abac/src/rule.rs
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

File-specific proposed acceptance (NotRun): Synthetic listed rule R carries a declared allow but supplied review decision is deny; display R as rule metadata and retain the independent denial.

Proposed acceptance IDs TA08, TA10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1629 · rust/crates/platform/access-control/abac/src/rule.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/rule.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/rule.rs.md)

Source Git blob: 94d1dbad74e35408d3a69ddaf9fb77aab795f1c4. Companion SHA-256: e55440594c2a332ad8e88472305ec0c11cd726f5d8eaf7c227f6318abb7003af.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml): vimbai_abac. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [enum Effect, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/rule.rs#L11)
- [fn value, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/rule.rs#L23)
- [fn parse, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/rule.rs#L32)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: ABAC rule-set identity and publication

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## ABAC rule-set identity and publication

### 14.1 Document identity

**Work package** ABAC rule-set identity and publication · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/rule.rs` · **Design path** `rust/crates/platform/access-control/abac/src/rule.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `c936eeeb43ebea559b34baaf0eb427b6af56e0e8` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** ABAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own rule shape validation, scoped key identity, mutation and deterministic retrieval.

### 14.3 Existing implementation

Rule.validate checks names, known operators and collection arity. RuleSet.add can replace an occupied ID. RuleSet.update retains the previous ID but can change its scope and bypass name uniqueness. for_resource sorts enabled matches by priority and name.

### 14.4 Architectural design

Stage typed rules in an immutable, scoped policy version. Use a unified validation path for creation and replacement. Operator compilation lives with typed comparison.

### 14.5 Directory and file structure

rule.rs owns rule/key/set. operator.rs compiles predicates. decision.rs consumes indexed active snapshots. store.rs publishes revisions.

### 14.6 File-level specifications

Propose create(draft, scope, expected), replace(key, draft, expected), disable(key, expected) producing a staged changed set or a typed failure. Publish via the facade only after durable commit.

### 14.7 Behavioural contracts

Validate identical immutable scope, recognized resource/action path, registered typed predicate, valid optional message and stable unique name before staging. Reject duplicate ID creates and duplicate normalized names. Deny replace/no-scope lookups with no mutation. Sort active candidates by priority descending and canonical ID ascending.

### 14.8 Data contracts

Persist rule key, scope, resource, action constraint, attribute schema version, normalized operator/operand, effect, priority, revision and status. Represent all-actions explicitly. Same-scope naming and cross-scope uniqueness are separate constraints.

### 14.9 Financial invariants

Financial threshold rules receive approved exact units and versioned interpretation. A rule record never confers authorization by itself.

### 14.10 Error handling

Return structured invalid field/operator, duplicate key, revision conflict, incompatible schema and required data unavailable. Diagnostic path excludes operand data.

### 14.11 Integration

Rule changes feed a single snapshot view for evaluators. Preserve compatibility management endpoints and publish committed version/outbox via the application composition and storage.

### 14.12 Migration

Compile and classify legacy rows first. Review unsupported operators, changed storage scope and names before adopting an immutable policy version. Preserve legacy-only behavior in separate tests.

### 14.13 Security and privacy

Scoped policy administration, trusted fact provenance and guarded exposure of protected decision explanations are required.

### 14.14 Resource management

Use indexes on scope/resource/action, bounded snapshot validation and typed exhaustion. No fixed policy size.

### 14.15 Implementation sequence

Pin attribute vocabulary → implement shared validation and revisioned set changes → facade publication → route integration.

### 14.16 Verification

Plan create_cannot_replace_rule, replacement_keeps_scope_and_unique_name, equal_priority_uses_id_order and unknown_operator_does_not_publish.

### 14.17 Acceptance criteria

D4 requires approved attribute schema and version/cutover policy. Acceptance requires no ambiguous read or malformed publish.

### 14.18 Outstanding decisions

Naming, canonical action inventory and audited compatibility remain pending. No tests or freeze.
