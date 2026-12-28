# lib.rs

**Contract:** TRUST5-119 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/src/lib.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Publish tenant and organisation facade without exposing storage internals; typed context includes authoritative scope and revision; imported names remain compatibility only.

## Boundary

Tenancy owns scoped lifecycle and membership, not access policy or legal/economic ownership.

## Failure

TenantFacadeProfileUnsupported cannot default to global scope.

## Acceptance fixture TRUST5-119-A1

Legacy read adapter and new scoped read return equivalent authorised meaning; collision across tenant does not widen access.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


# Ownership

This file owns declared module wiring and exports in [`rust/crates/platform/tenancy/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs). Start at the pinned review anchor **mod access**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 21, source observation at 2187ba166dcc (Git blob 036156dd2922b7d18bc0a1f57c0409e084d1b9f7): The crate exposes access and organisation, used by API scope gates.

Proposed protected behavior: Expose authoritative association and eligible membership facts for a named cut. Do not issue identity sessions, duplicate Permission definitions, or own Book storage, key distribution, or journal treatment. Consumers request evidence rather than editing association themselves.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: ADR-010 and single-writer handoff govern; no attached-Book fallback, ordinary detach or restored writer authority.

Observed pinned source `rust/crates/platform/tenancy/src/lib.rs:14` (`pub mod organisation;`): Tenancy root declares organization and access modules separately.

Reconciliation rule: Organization membership metadata and access decisions remain distinct record classes; a module declaration cannot establish permission.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/tenancy/src/lib.rs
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

Protected representation: Version scope readback and typed association kinds; preserve old role labels on legacy projections.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Synthetic membership reference M and deny record D share Book scope; view retains M as membership and D as recorded decision.

Proposed acceptance IDs BT01, BT02, BT07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F1692 · rust/crates/platform/tenancy/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs.md)

Source Git blob: 036156dd2922b7d18bc0a1f57c0409e084d1b9f7. Companion SHA-256: 61dd15d69967f95070f48b82a95a143ef6b81f73f40cfbb775e64823870a94c1.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/Cargo.toml): vimbai_tenancy. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod access, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs#L13)
- [mod organisation, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs#L14)

### Implementation boundary

**Preserve:** ADR-010 and single-writer handoff govern; no attached-Book fallback, ordinary detach or restored writer authority.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Tenancy library boundary and exports

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Tenancy library boundary and exports

### 14.1 Document identity

**Work package** Tenancy library boundary and exports · P2 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/tenancy/src/lib.rs` · **Design path** `rust/crates/platform/tenancy/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `036156dd2922b7d18bc0a1f57c0409e084d1b9f7` · **Review** Complete source reviewed

**Authority and responsible component** Tenancy platform. ADR-010 owns the membership rule and organisation lifecycle. ADR-007 owns persistence.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Expose tenancy and organisation membership vocabulary without embedding transport or ledger rules.

### 14.3 Existing implementation

The root forbids unsafe, exposes `access` and `organisation`, and reexports `allows`, `Access` and two record kinds. API server calls both modules directly. Offline sync currently supplies lower-level Book operations.

### 14.4 Architectural design

Retain compatibility exports while adding the provider-neutral membership reader and validated evidence. Public authority-construction interfaces stay inaccessible to raw transport callers.

### 14.5 Directory and file structure

`lib.rs` owns crate lint and exports. `access.rs` owns resolution and `organisation.rs` owns lifecycle. Cargo manifest owns direct dependencies.

### 14.6 File-level specifications

Maintain `Access` as compatibility view until callers migrate. Re-export only read-only new evidence and required operation/record identities. Place opaque constructors in the module that validates them.

### 14.7 Behavioural contracts

Crate construction introduces no runtime global state. Each consuming runtime provides the applicable store and trusted actor. Prefer one-way dependency use without importing the API or gateway.

### 14.8 Data contracts

Two existing record labels stay wire/persistence compatible. Refer to the owning module for schema and authorization versions.

### 14.9 Financial invariants

Tenancy gives a scoped decision to financial services. It does not supply a posting token.

### 14.10 Error handling

Re-export or adapt structured scoped failures according to the source module. Do not add generic retry or error swallowing at crate root.

### 14.11 Integration

Preserve API external entry points during transition. Adapter/identity providers are injected by application composition. The crate has no start or shutdown hook.

### 14.12 Migration

Introduce audited new interfaces alongside legacy ones. Remove older public forms only after caller reconciliation and compatibility verification.

### 14.13 Security and privacy

Keep forbid-unsafe and hide grant constructors from unauthorized callers. No secret storage or operator configuration at crate root.

### 14.14 Resource management

Exports allocate no resources. Each operation delegates to its owning budget.

### 14.15 Implementation sequence

Approve access/lifecycle surfaces → implement owners → add exports → migrate consumer imports and verify public compatibility.

### 14.16 Verification

Plan external compile cases for valid public evidence reads and inaccessible privileged constructors. Review actual dependents for undocumented direct record mutation.

### 14.17 Acceptance criteria

D4 depends on access and organisation boundaries and exact export ownership. Integration succeeds when supported legacy callers compile and the new public facade cannot manufacture authority.

### 14.18 Outstanding decisions

New export list awaits scoped operation contracts. No runtime tests or freeze.
