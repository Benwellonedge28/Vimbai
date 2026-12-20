<!-- Admission / resource availability; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource availability contract for Cache `admission/evaluation`. The planned target `src/admission/evaluation/resource_availability.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 844.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated by this companion.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For resource availability, isolate scope and workload, and enforce configured resource policy. Surface incomplete outcomes; coalesce only matching authorized requests and do not change owner records. Cache values are derived. Stale, inaccessible, missing and verified zero are different outcomes; only the authorized owner can qualify an authoritative result.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Admission / resource availability
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible resource availability work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For resource availability, isolate scope and workload, and enforce configured resource policy. The latter must retain prior qualified state and cannot grant authority.
