<!-- Memory accounting scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the memory accounting contract for Cache `backends/memory`. The pinned owner design declares `src/backends/memory/memory_accounting.rs` at line 752.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. For memory accounting, link the backends / memory record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
owning source response and approved cache policy
   ↓
Memory accounting scoped evidence
   ↓
scoped acceleration consumer
~~~

# Scalability

No semantic limit is imposed on eligible memory accounting work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two canonical entries share a caption and differ in byte sizes; total is exact only with complete coverage.
