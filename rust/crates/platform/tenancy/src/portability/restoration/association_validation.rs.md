<!-- Tenancy association validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the association validation contract for Tenancy `portability/restoration`. The planned target `src/portability/restoration/association_validation.rs` appears in the pinned master at source line 1255.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For association validation, bind the portability / restoration record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
legacy crosswalk and original scoped operation evidence
   ↓
Tenancy association validation
   ↓
Tenancy lifecycle and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible association validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** After a lost revision reply, original ID lookup returns the applied lifecycle revision once. A snapshot with swapped memberships is blocked even if row totals agree. Separately verify this association validation read model reports unavailable rather than making an unqualified owner result appear complete.
