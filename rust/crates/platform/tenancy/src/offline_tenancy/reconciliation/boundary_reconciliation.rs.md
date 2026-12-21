<!-- Offline tenancy / boundary reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the boundary reconciliation contract for Tenancy `offline_tenancy/reconciliation`. The planned target `src/offline_tenancy/reconciliation/boundary_reconciliation.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1197.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For boundary reconciliation, bind the offline tenancy / reconciliation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Only scoped descriptive evidence and history are in this boundary. It cannot modify permission, role, device, or lifecycle authority.

# Integration

~~~text
legacy crosswalk and original scoped operation evidence
   ↓
Offline tenancy / boundary reconciliation
   ↓
Tenancy lifecycle and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible boundary reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/offline_tenancy/reconciliation/boundary_reconciliation.rs, use an isolated fixture for this contract: For boundary reconciliation, bind the offline tenancy / reconciliation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
