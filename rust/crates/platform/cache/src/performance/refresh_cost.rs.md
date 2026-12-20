<!-- Cache refresh cost; planned design only, no implementation claimed. -->

# Ownership

This file owns the refresh cost contract for Cache `performance`. The planned target `src/performance/refresh_cost.rs` appears in the pinned master at source line 2412.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For refresh cost, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Cache refresh cost
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible refresh cost work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A 600-item tenant workload hits its configured budget; another tenant can still load. Evicted values remain available at their source, and duplicate lookup does not duplicate refresh work. Separately verify this refresh cost read model reports unavailable rather than making an unqualified owner result appear complete.
