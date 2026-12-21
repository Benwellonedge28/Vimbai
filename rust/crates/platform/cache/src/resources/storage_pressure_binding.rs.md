<!-- Resources / storage pressure binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the storage pressure binding contract for Cache `resources`. The planned target `src/resources/storage_pressure_binding.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2149.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For storage pressure binding, isolate scope and workload, and enforce configured resource policy. Surface incomplete outcomes; coalesce only matching authorized requests and do not change owner records. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Resources / storage pressure binding
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible storage pressure binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/resources/storage_pressure_binding.rs, use an isolated fixture for this contract: For storage pressure binding, isolate scope and workload, and enforce configured resource policy. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
