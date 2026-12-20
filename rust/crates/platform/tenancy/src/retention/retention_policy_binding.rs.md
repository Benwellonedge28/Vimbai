<!-- Retention / retention policy binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the retention policy binding contract for Tenancy `retention`. The planned target `src/retention/retention_policy_binding.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1306.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For retention policy binding, bind the retention record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. This is limited to administrative identifiers, evidence, read models and history. No membership, role, permission, or device state can be issued or changed here.

# Integration

~~~text
legacy crosswalk and original scoped operation evidence
   ↓
Retention / retention policy binding
   ↓
Tenancy lifecycle and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible retention policy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/retention/retention_policy_binding.rs, use an isolated fixture for this contract: For retention policy binding, bind the retention record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
