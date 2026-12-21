<!-- Resource Requirements scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource requirements contract for Cache `workloads`. The pinned owner design declares `src/workloads/resource_requirements.rs` at line 2819.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For resource requirements, isolate scope and workload, and enforce configured resource policy. Surface incomplete outcomes; coalesce only matching authorized requests and do not change owner records.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Resource Requirements scoped contract
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible resource requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A 600-item tenant workload hits its configured budget; another tenant can still load. Evicted values remain available at their source, and duplicate lookup does not duplicate refresh work. File-specific observation to verify: For resource requirements, isolate scope and workload, and enforce configured resource policy. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
