# Ownership

This file owns the incomplete batch contract for Integrations `reliability/recovery`. The planned target `src/reliability/recovery/incomplete_batch.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1488.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1488; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. For incomplete batch, record the reliability / recovery fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Incomplete batch summary retains exact processed and unobserved item references under original batch edition, not a fabricated complete count.

# Integration

```text
scoped transfer cursor and durable checkpoint
   ↓
incomplete batch
   ↓
same-scope resume and migration review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible incomplete batch work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock batch B has 5 expected rows with evidence for 3. Report 3 observed and 2 unobserved, no retry.

Apply [I04](../../../INTEGRATIONS-ACCEPTANCE-169.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
