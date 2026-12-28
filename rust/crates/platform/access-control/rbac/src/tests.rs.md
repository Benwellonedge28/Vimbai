# tests.rs design contract

**Contract:** TRUST8-124 · **Owner lane:** Access Control · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/tests.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Test hierarchy cycles, scoped matching, expiry and priority separately from operative decision composition.

## Boundary and compatibility

Permission facts do not replace the exact current Security decision or downstream owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RbacGraphRegression if cycle publishes or foreign role contributes. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-124-A1

A valid parent chain contributes once; stale/cyclic replacement cannot change current qualified graph. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/access-control/rbac/src/tests.rs:10](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/access-control/rbac/src/tests.rs#L10).

Observed source: Pinned role-test setup defines a deterministic fixture timestamp rather than relying on the wall clock.

Required boundary: Role-fixture reports preserve fixture clock reference and scoped test build; a recorded result from a different clock or scope does not establish current authorization or feature test completion.

**File-specific proposed acceptance (NotRun):** Toy test report A names fixture clock C1 while report B names C2 and lacks result. Preserve the distinct inputs and label B NotRun; do not claim any live grant or protected state change.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/rbac/src/tests.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/tests.rs). Start at the pinned review anchor **const NOW**, line 10; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/rbac/src/tests.rs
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

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1638 · rust/crates/platform/access-control/rbac/src/tests.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/tests.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/tests.rs.md)

Source Git blob: 47df43c0262f7fff8d033583d5a99e2159878f7d. Companion SHA-256: b61a0a2bfc7200993b329e1f5420afaa84fd7ab2304a6fb46d0a811831e9bdcb.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/Cargo.toml): vimbai_rbac. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const NOW, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/tests.rs#L10)
- [fn store, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/tests.rs#L12)
- [fn a_permission_is_a_resource_and_an_action, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/tests.rs#L34)

Local test declarations located: 15; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: RBAC compatibility and protected-policy tests

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## RBAC compatibility and protected-policy tests

### 14.1 Document identity

**Work package** RBAC compatibility and protected-policy tests · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/tests.rs` · **Design path** `rust/crates/platform/access-control/rbac/src/tests.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `47df43c0262f7fff8d033583d5a99e2159878f7d` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** RBAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own deterministic unit fixtures for compatibility behavior and the separately approved protected policy interfaces.

### 14.3 Existing implementation

Legacy fixtures cover parsed permission, wildcard scope, role inheritance, denies, expiry, revocation and effective grants. Tests are source evidence and were reviewed here.

### 14.4 Architectural design

assignments_are_unique_per_person_org_and_role explicitly assigns an org-1 role in org-2. Preserve the assertion only for legacy fixtures, and require same-scope roles in protected policy. Test graphs inserted with parents as well as set_parents.

### 14.5 Directory and file structure

Keep evaluator-local tests here and add independent API/SQL integration coverage to their owning harnesses.

### 14.6 File-level specifications

Use std test functions and existing JSON fixtures for legacy. Construct typed strict fixtures via the same validated interface as the policy compiler.

### 14.7 Behavioural contracts

Repeat deterministic evaluation against a fixed trusted clock and explicit revision. Verify complete outcomes, including error, obligations and evidence, for both positive and negative cases.

### 14.8 Data contracts

Fixture scope IDs and policy inputs are synthetic and must preserve typed distinctions. Do not borrow real Book data or production keys.

### 14.9 Financial invariants

Test posting-adjacent values as exact typed inputs. Ledger correctness belongs to ledger suites.

### 14.10 Error handling

Verify typed errors on invalid state and unchanged snapshot after failed changes. Test harness reports assertion failure via normal Rust test.

### 14.11 Integration

The unit suite runs without a store, hosted service or identity provider. End-to-end policy refresh and revocation need the consumer/provider harness.

### 14.12 Migration

Keep old vectors named as compatibility tests while adding strict cases. Remove the compatibility corpus only when owners approve retirement.

### 14.13 Security and privacy

Test wrong-scope, unverified or stale evidence without publishing protected data. Retain deterministic redacted diagnostics.

### 14.14 Resource management

Use bounded generated fixture depth and work under test runner settings. Exact assertions do not depend on host clocks.

### 14.15 Implementation sequence

Land strict interface contract → add focused fixtures and property corpus → link real integration suites.

### 14.16 Verification

Plan strict_assignment_rejects_cross_scope_role, insertion_rejects_cycle_before_publication, active_assignment_expiry_is_exclusive. Include fixture variants for changed order and negative boundary cases.

### 14.17 Acceptance criteria

D4 requires finalized owning strict signatures. Acceptance requires both compatibility and strict suites to produce the declared outcomes.

### 14.18 Outstanding decisions

No runtime tests executed or design freeze. Integration readiness depends on policy and storage owners.
