# Ownership

This file owns the transaction requirements contract for Integrations `persistence`. The planned target `src/persistence/transaction_requirements.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1985.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1985; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. For transaction requirements, record the persistence fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Persistence evidence metadata preserves exact operation checkpoint and owner-result references independently, never treating a stored intermediate row as full completion.

# Integration

```text
scoped transfer cursor and durable checkpoint
   ↓
transaction requirements
   ↓
same-scope resume and migration review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible transaction requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock durable staging entry S exists but owner record result missing. Report stored S and owner effect unresolved, no data mutation.

Apply [I04](../../INTEGRATIONS-ACCEPTANCE-169.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
