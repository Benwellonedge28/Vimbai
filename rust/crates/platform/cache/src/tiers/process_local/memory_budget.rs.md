<!-- Tiers / memory budget; planned design only, no implementation claimed. -->

# Ownership

This file owns the memory budget contract for Cache `tiers/process_local`. The planned target `src/tiers/process_local/memory_budget.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 681.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. For memory budget, isolate scope and workload, and enforce configured resource policy. Surface incomplete outcomes; coalesce only matching authorized requests and do not change owner records. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
owning source response and approved cache policy
   ↓
Tiers / memory budget
   ↓
scoped acceleration consumer
~~~

# Scalability

No semantic limit is imposed on eligible memory budget work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/tiers/process_local/memory_budget.rs, use an isolated fixture for this contract: For memory budget, isolate scope and workload, and enforce configured resource policy. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
