<!-- Memory efficiency scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the memory efficiency contract for Cache `performance`. The pinned owner design declares `src/performance/memory_efficiency.rs` at line 2414.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For memory efficiency, link the performance record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Memory efficiency scoped evidence
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible memory efficiency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Compare exact bytes with equal scoped row counts and budgets; partial runs stay incomparable.
