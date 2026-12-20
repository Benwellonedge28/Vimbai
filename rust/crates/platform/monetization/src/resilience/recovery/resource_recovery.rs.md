<!-- Resilience / resource recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource recovery contract for Monetization `resilience/recovery`. The planned target `src/resilience/recovery/resource_recovery.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1822.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Resume with original operation; mixed partial writes cannot appear activated. Offline cache must preserve authorized local access without extending expired premium entitlement. For resource recovery, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
durable original merchant intent and scoped entitlement state
   ↓
Resilience / resource recovery
   ↓
recovery and portability owners
~~~

# Scalability

No semantic limit is imposed on eligible resource recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `writer_epoch`, `plan_edition`, `checkpoint`, `materialization_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/resilience/recovery/resource_recovery.rs, use an isolated fixture for this contract: For resource recovery, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
