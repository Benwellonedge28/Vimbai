# lib.rs design contract

**Contract:** TRUST8-123 · **Owner lane:** Access Control · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose role assignments and permission facts from exact current snapshots. Enrollment and protected owner acceptance are outside facade.

## Boundary and compatibility

Permission facts do not replace the exact current Security decision or downstream owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RoleFacadeUnqualified refuses positive effect grant claims. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-123-A1

Same registered role in two Books does not imply equivalent applicable scope. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/platform/access-control/rbac/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/lib.rs). Start at the pinned review anchor **mod assignment**, line 14; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/access-control/rbac/src/lib.rs:14` (`pub mod assignment;`): Role access module root declares assignments, role definitions, permission descriptors and store independently.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Library consumers maintain assignment, role definition and decision record identities as distinct evidence types, without conflating a catalog row with an evaluated permission.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/rbac/src/lib.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Synthetic records A, R and D use the same display caption; typed review preserves their separate identities and denied outcome.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1634 · rust/crates/platform/access-control/rbac/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/lib.rs.md)

Source Git blob: 1ca7abd0c7bfc68858f7bdfe744a1193adeb68f7. Companion SHA-256: 345327ca192a2af402c516eac943b1acc473a832ee6e70b709c07a256ca1c385.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/Cargo.toml): vimbai_rbac. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod assignment, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/lib.rs#L14)
- [mod permission, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/lib.rs#L15)
- [mod role, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/rbac/src/lib.rs#L16)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: RBAC public module boundary

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## RBAC public module boundary

### 14.1 Document identity

**Work package** RBAC public module boundary · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/lib.rs` · **Design path** `rust/crates/platform/access-control/rbac/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `1ca7abd0c7bfc68858f7bdfe744a1193adeb68f7` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** RBAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own crate exports and lint policy for RBAC. Provide access to the data/evaluator components without creating a process-wide authority.

### 14.3 Existing implementation

The root forbids unsafe source and exposes assignment, permission, role and store; Assignment, AssignmentError, AssignmentStore, Permission, EffectivePermissions, Role, RoleCatalogue, RoleError, Decision and RbacStore. Unit tests are included via cfg(test). No direct production consumer outside this crate is recorded in the pinned lock graph.

### 14.4 Architectural design

Keep compatibility names available and introduce only the module-owned validated types to the public facade. Keep protected construction internal.

### 14.5 Directory and file structure

The crate root governs module registration and reexports. Each source module retains its implementation and contract.

### 14.6 File-level specifications

Strict parser types can be additive. The legacy Decision and public role/store API remain until verified callers migrate. Modules retain namespace ownership and explicit visibility.

### 14.7 Behavioural contracts

Exports are compile-time composition only. Loading the crate allocates no mutable global state. Runtime operation requires the applicable verified snapshot.

### 14.8 Data contracts

Type names and versioned public boundaries are source compatibility metadata. Serialization belongs to the owning module.

### 14.9 Financial invariants

Exports confer no posting authority and initialization changes no financial state.

### 14.10 Error handling

Expose structured module errors where applicable. No root-level error recovery policy.

### 14.11 Integration

Match module ownership and the workspace layer restrictions. Future API registry imports only the declared stable types.

### 14.12 Migration

Existing paths remain valid through adoption. Restrict removal of reexports to approved change control.

### 14.13 Security and privacy

Keep forbid-unsafe and prevent unauthorized authority construction through public reexports.

### 14.14 Resource management

No separate allocation or operational limit at the crate root.

### 14.15 Implementation sequence

Qualify owning modules, add compatible exports, and run compile checks for intended consumers.

### 14.16 Verification

Plan rbac_core_exports_compile and rbac_unverified_state_has_no_authority_constructor.

### 14.17 Acceptance criteria

D4 requires the final scoped snapshot/public type list. Implementation acceptance requires compatibility and valid export privacy.

### 14.18 Outstanding decisions

Public integration types await snapshot and application review. No tests or freeze.
