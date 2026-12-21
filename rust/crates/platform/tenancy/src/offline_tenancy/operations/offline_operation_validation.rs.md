<!-- Offline tenancy / offline operation validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the offline operation validation contract for Tenancy `offline_tenancy/operations`. The planned target `src/offline_tenancy/operations/offline_operation_validation.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1190.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For offline operation validation, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Never restore revoked authority or silently relabel data. Only scoped descriptive evidence and history are in this boundary. It cannot modify permission, role, device, or lifecycle authority.

# Integration

~~~text
legacy crosswalk and original scoped operation evidence
   ↓
Offline tenancy / offline operation validation
   ↓
Tenancy lifecycle and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible offline operation validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/offline_tenancy/operations/offline_operation_validation.rs, use an isolated fixture for this contract: For offline operation validation, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
