<!-- Access tracking scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the access tracking contract for Cache `concurrency`. The pinned owner design declares `src/concurrency/access_tracking.rs` at line 1899.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For access tracking, link the concurrency record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Access tracking scoped evidence
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible access tracking work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two same-cut access observations remain tracked without inferring an owner update.
