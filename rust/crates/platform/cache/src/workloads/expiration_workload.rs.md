<!-- Workloads / expiration workload; planned design only, no implementation claimed. -->

# Ownership

This file owns the expiration workload contract for Cache `workloads`. The planned target `src/workloads/expiration_workload.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2815.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated here.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For expiration workload, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. An authorized authoritative lookup is independent of a cache result. Stale, absent, unknown and verified zero are distinct states.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Workloads / expiration workload
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible expiration workload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For expiration workload, carry edition or generation, the effective and observed cutoffs and the applicable policy. Advance the injected clock across the relevant half-open interval boundary, then present the previously valid version; verify the returned stale, unknown, or ineligible state without extending it.
