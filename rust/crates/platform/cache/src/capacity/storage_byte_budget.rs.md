<!-- Capacity / storage byte budget; planned design only, no implementation claimed. -->

# Ownership

This file owns the storage byte budget contract for Cache `capacity`. The planned target `src/capacity/storage_byte_budget.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 873.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated here.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For storage byte budget, isolate scope and workload, and enforce configured resource policy. Surface incomplete outcomes; coalesce only matching authorized requests and do not change owner records. An authorized authoritative lookup is independent of a cache result. Stale, absent, unknown and verified zero are distinct states.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Capacity / storage byte budget
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible storage byte budget work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For storage byte budget, isolate scope and workload, and enforce configured resource policy. Advance the injected clock across the relevant half-open interval boundary, then present the previously valid version; verify the returned stale, unknown, or ineligible state without extending it.
