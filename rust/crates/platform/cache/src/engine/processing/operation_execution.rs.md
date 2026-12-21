# Ownership

This file owns the operation execution contract for Cache `engine/processing`. The planned target `src/engine/processing/operation_execution.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at pinned source line 463.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. For operation execution, link the engine / processing record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Execution must never report a completed mutation from an unacknowledged adapter operation, or block a supported owner read behind it.

# Integration

```text
owning source response and approved cache policy
   ↓
operation execution
   ↓
scoped acceleration consumer
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible operation execution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Inject a timeout after adapter invocation. Observe uncertain cache outcome and successful owner lookup separately, without automatic owner-side writes.

Original acceptance context: Apply [C01](../../../CACHE-ACCEPTANCE-170.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
