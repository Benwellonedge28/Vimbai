# Ownership

This file owns the backends / testing module surface contract for Cache `backends/testing`. The planned target `src/backends/testing/mod.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at pinned source line 770.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. Expose the mapped local interfaces: `deterministic_backend.rs`, `failure_backend.rs`, `simulated_backend.rs`. Importing the module performs no cache population, authoritative write or reference activation.

A scripted adapter must inject an availability failure independently from key absence to exercise both production branches.

# Integration

```text
owning source response and approved cache policy
   ↓
backends / testing module surface
   ↓
scoped acceleration consumer
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible backends / testing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Replay the same lookup script first with Miss and then Unavailable. Observe separate diagnostics and identical qualified source result; fixture failures cannot mark a cache hit.

Original acceptance context: Apply [C01](../../../CACHE-ACCEPTANCE-170.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
