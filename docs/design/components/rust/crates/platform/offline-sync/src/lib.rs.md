

# Offline sync library boundary

## 14.1 Document identity

**Work package** Offline sync library boundary · P2, P8, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/offline-sync/src/lib.rs` · **Design path** `docs/design/components/rust/crates/platform/offline-sync/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `097bea9f66a2eed68de5f9ae1ca8ddd1ba1059a9` · **Review** Complete root and manifest. Direct membership and runtime consumers located.

**Authority and responsible component** Offline-sync owns encrypted operation replication and standalone device workflows. Tenancy owns membership, store owns durability and ledger-core owns posting.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Expose the offline-sync platform modules that own encrypted Book workflows and conflict planning.

## 14.3 Existing implementation

The crate root forbids unsafe and publicly exposes conflict and sync. API server consumes the sync handlers, and tenancy reads Book and standalone membership helper data from the crate.

## 14.4 Architectural design

Keep interface direction explicit and give the authority-neutral read view a stable boundary. No duplicated membership policy in the crate root.

## 14.5 Directory and file structure

lib.rs owns exports. sync.rs owns operations and conflict.rs owns pure planning. The Cargo manifest keeps compile dependencies explicit.

## 14.6 File-level specifications

Preserve existing module paths during migration. Expose only read-only validated types or operation inputs approved by their owning module. Do not re-export protected builder constructors.

## 14.7 Behavioural contracts

No boot process or implicit globals at root. Callers inject the required authenticated provider and negotiate version.

## 14.8 Data contracts

Recorded representations belong to the owning operation modules; the root defines source visibility only.

## 14.9 Financial invariants

This module exposes no posting functionality and performs no financial arithmetic.

## 14.10 Error handling

Propagate declared typed error contracts from sync and conflict without adding defaults.

## 14.11 Integration

Reconcile API-server and tenancy imports before narrowing exposure. Use a dependency-neutral read view to avoid reverse platform dependencies.

## 14.12 Migration

Stage additive façade exports first and mark old operations for staged migration only after actual callers are reconciled.

## 14.13 Security and privacy

Maintain Safe Rust and prohibit authority-bearing lookups solely from external scope strings in new additions.

## 14.14 Resource management

No root-owned runtime resources. Provider and operation budgets are declared in their owning docs.

## 14.15 Implementation sequence

Approve module ownership → expose validated types → verify caller compilation → retire obsolete exports where authorized.

## 14.16 Verification

Plan offline_sync_exports_compile_for_api and authority_construction_is_private, with workspace cycle check.

## 14.17 Acceptance criteria

D4 depends on final integration paths for membership and validated envelope exports.

## 14.18 Outstanding decisions

Determine final neutral membership reader location. No tests or freeze.
