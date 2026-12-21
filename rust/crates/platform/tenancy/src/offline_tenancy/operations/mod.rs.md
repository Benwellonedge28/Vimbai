# Ownership

This file owns the offline tenancy / operations module surface contract for Tenancy `offline_tenancy/operations`. The planned target `src/offline_tenancy/operations/mod.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1187.

Exact planned placement: [pinned master](../../../TENANCY-DESIGN.md) at source line 1187; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. Expose only these mapped local interfaces: `deferred_membership_change.rs`, `local_membership_resolution.rs`, `offline_operation_validation.rs`. Importing the module changes no authority or durable state.

Reconciliation rule: Offline membership metadata facade separates local membership descriptor, deferred proposal and independent reconciliation qualification without applying changes. Direct child contracts: `deferred_membership_change.rs`, `local_membership_resolution.rs`, `offline_operation_validation.rs`.

# Integration

```text
legacy crosswalk and original scoped operation evidence
   ↓
offline tenancy / operations module surface
   ↓
Tenancy lifecycle and migration owners
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible offline tenancy / operations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock local M rev2 observed, pending change rev3 and current owner evidence absent. Display rev2 local and rev3 pending, no new permission.

Apply [T04](../../../TENANCY-ACCEPTANCE-167.md#t04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
