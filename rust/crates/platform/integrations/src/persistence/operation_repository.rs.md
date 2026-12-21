# Ownership

This file owns the operation repository contract for Integrations `persistence`. The planned target `src/persistence/operation_repository.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1982.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1982; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. For operation repository, record the persistence fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: A stored operation descriptor keeps its original identity distinct from supplied outcome references and preserves absent outcomes.

# Integration

```text
scoped transfer cursor and durable checkpoint
   ↓
operation repository
   ↓
same-scope resume and migration review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible operation repository work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

## local-integrations-src-persistence-operation-repository

New local acceptance (NotRun): A fictional document import O1 has saved request and no result; read O1 as present with outcome unavailable.

Historical reference I04 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

Apply I04 (historical unresolved reference) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
