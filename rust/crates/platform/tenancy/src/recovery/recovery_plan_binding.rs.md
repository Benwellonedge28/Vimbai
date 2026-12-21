<!-- Recovery / recovery plan binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery plan binding contract for Tenancy `recovery`. The planned target `src/recovery/recovery_plan_binding.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1286.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For recovery plan binding, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Never restore revoked authority or silently relabel data. This is limited to administrative identifiers, evidence, read models and history. No membership, role, permission, or device state can be issued or changed here.

# Integration

~~~text
legacy crosswalk and original scoped operation evidence
   ↓
Recovery / recovery plan binding
   ↓
Tenancy lifecycle and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible recovery plan binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/recovery/recovery_plan_binding.rs, use an isolated fixture for this contract: For recovery plan binding, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
