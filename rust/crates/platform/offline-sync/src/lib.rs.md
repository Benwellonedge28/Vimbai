# lib.rs

**Contract:** TRUST5-114 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/lib.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Define the crate facade and public compatibility boundary; preserve existing symbols and separate staged from owner-confirmed outcomes when introducing editioned APIs.

## Boundary

Offline Sync owns staging and progress; domain owners confirm protected or financial effects.

## Failure

FacadeVersionUnsupported at an explicit negotiation boundary, never by silently reinterpreting legacy success.

## Acceptance fixture TRUST5-114-A1

Enumerate existing exported names from pinned source before cutover, compile one authorized legacy downstream qualification fixture plus new staged fixture.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 111 readiness rider: Keep generic sync separate from the protected financial chain

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `097bea9f66a2eed68de5f9ae1ca8ddd1ba1059a9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Offline Sync facade and separate ledger owner

**Typed input and preconditions:** BookScope, transfer record family, device admission and receipt kind; pinned exposes Book sync and conflict modules..

**Required result:** Generic sync may update eligible scoped delivery state. Qualified journal outcomes require separate authority and replica receipts.

**Failure/no-effect boundary:** No global egress or posting from generic transfer.

**Acceptance cases (NotRun):**

- B111-18-A: Eligible encrypted entry updates transfer only.
- B111-18-B: Absent current membership returns scoped denial while history retained.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/platform/offline-sync/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/offline-sync/src/lib.rs). Start at the pinned review anchor **mod conflict**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/offline-sync/src/lib.rs:10` (`pub mod conflict;`): The sync facade declares conflict and sync as separate modules.

Revision 49 source observation at 2187ba166dcc (blob 097bea9f66a2eed68de5f9ae1ca8ddd1ba1059a9): Sync and conflict are distinct modules.

Proposed protected behavior: Expose only qualified capabilities and never make a transport result financial owner evidence.

Product label, descriptor and legacy tier are distinct from ownership, policy and capability approval. File-specific preservation: Keep original identity and ordering; transport, job result and owner effect are independent.

Reconciliation rule: Expose conflict comparison observations and replica data observations with separate result types and source cut references; no result implies a merge occurred.

# Integration

```text
versioned descriptor and authorized compatibility facts
   ↓
rust/crates/platform/offline-sync/src/lib.rs
   ↓
registry, scoped caller or profile composition
```

# Scalability

No semantic limit is imposed on the number of approved profile descriptors or compatibility records by this design. Existing limits remain visible compatibility behavior; meter registry validation and catalog reads explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Hold unknown mappings, unsupported reader versions and missing approvals; do not silently coerce the legacy tier.

# Serialization

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Given mock comparison result available but independently observed replica result absent, preserve both statuses and no completed merge.

Proposed acceptance IDs OF01, OF04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test legacy read compatibility, approved same-Book revision and ambiguous cross-owner mapping. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1688 · rust/crates/platform/offline-sync/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/offline-sync/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/offline-sync/src/lib.rs.md)

Source Git blob: 097bea9f66a2eed68de5f9ae1ca8ddd1ba1059a9. Companion SHA-256: fc368c1055d29389232c5c8521fa6dda7788d5bd9b38099edd7dc2f95a02c732.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/offline-sync/Cargo.toml): vimbai_service_offline_sync. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod conflict, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/offline-sync/src/lib.rs#L10)
- [mod sync, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/offline-sync/src/lib.rs#L11)

### Implementation boundary

**Preserve:** Keep original identity and ordering; transport, job result and owner effect are independent.

**Descriptor and mapping:** Keep old stored tokens and explicitly qualify each proposed descriptor. Test unknown descriptor, unchanged legacy creation and one newly eligible profile without fallback.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Offline sync library boundary

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Offline sync library boundary

### 14.1 Document identity

**Work package** Offline sync library boundary · P2, P8, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/offline-sync/src/lib.rs` · **Design path** `rust/crates/platform/offline-sync/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `097bea9f66a2eed68de5f9ae1ca8ddd1ba1059a9` · **Review** Complete root and manifest. Direct membership and runtime consumers located.

**Authority and responsible component** Offline-sync owns encrypted operation replication and standalone device workflows. Tenancy owns membership, store owns durability and ledger-core owns posting.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Expose the offline-sync platform modules that own encrypted Book workflows and conflict planning.

### 14.3 Existing implementation

The crate root forbids unsafe and publicly exposes conflict and sync. API server consumes the sync handlers, and tenancy reads Book and standalone membership helper data from the crate.

### 14.4 Architectural design

Keep interface direction explicit and give the authority-neutral read view a stable boundary. No duplicated membership policy in the crate root.

### 14.5 Directory and file structure

lib.rs owns exports. sync.rs owns operations and conflict.rs owns pure planning. The Cargo manifest keeps compile dependencies explicit.

### 14.6 File-level specifications

Preserve existing module paths during migration. Expose only read-only validated types or operation inputs approved by their owning module. Do not re-export protected builder constructors.

### 14.7 Behavioural contracts

No boot process or implicit globals at root. Callers inject the required authenticated provider and negotiate version.

### 14.8 Data contracts

Recorded representations belong to the owning operation modules; the root defines source visibility only.

### 14.9 Financial invariants

This module exposes no posting functionality and performs no financial arithmetic.

### 14.10 Error handling

Propagate declared typed error contracts from sync and conflict without adding defaults.

### 14.11 Integration

Reconcile API-server and tenancy imports before narrowing exposure. Use a dependency-neutral read view to avoid reverse platform dependencies.

### 14.12 Migration

Stage additive façade exports first and mark old operations for staged migration only after actual callers are reconciled.

### 14.13 Security and privacy

Maintain Safe Rust and prohibit authority-bearing lookups solely from external scope strings in new additions.

### 14.14 Resource management

No root-owned runtime resources. Provider and operation budgets are declared in their owning docs.

### 14.15 Implementation sequence

Approve module ownership → expose validated types → verify caller compilation → retire obsolete exports where authorized.

### 14.16 Verification

Plan offline_sync_exports_compile_for_api and authority_construction_is_private, with workspace cycle check.

### 14.17 Acceptance criteria

D4 depends on final integration paths for membership and validated envelope exports.

### 14.18 Outstanding decisions

Determine final neutral membership reader location. No tests or freeze.
