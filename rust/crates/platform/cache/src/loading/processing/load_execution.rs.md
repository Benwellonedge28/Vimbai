# Ownership

This file owns the load execution contract for Cache `loading/processing`. The planned target `src/loading/processing/load_execution.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at pinned source line 1322.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For load execution, link the loading / processing record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

A load completing after cancellation is not admitted to cache unless another eligible waiter remains for the same snapshot.

# Integration

```text
authorized workload estimates and runtime budget
   ↓
load execution
   ↓
bounded cache loader and durable fallback
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible load execution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Cancel the only generation-5 requester before the source returns. Observe no inserted entry; an independent tenant’s admitted request still completes.

Original acceptance context: Apply [C04](../../../CACHE-ACCEPTANCE-170.md#c04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
