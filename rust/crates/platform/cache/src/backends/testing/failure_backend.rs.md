<!-- Failure backend scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the failure backend contract for Cache `backends/testing`. The pinned owner design declares `src/backends/testing/failure_backend.rs` at line 772.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. For failure backend, link the backends / testing record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
owning source response and approved cache policy
   ↓
Failure backend scoped evidence
   ↓
scoped acceleration consumer
~~~

# Scalability

No semantic limit is imposed on eligible failure backend work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A is accepted and B unavailable; B cannot become a miss.
