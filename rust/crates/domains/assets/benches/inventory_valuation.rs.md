# Ownership

This file owns the inventory valuation contract for Assets `benches`. The planned target `benches/inventory_valuation.rs` appears in the [pinned master](../ASSETS-DESIGN.md) at source line 854.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

# Invariants

Restore preserves history but not writer authority. Reject switched components or mismatched owner links even if totals and counts remain equal. Use isolated synthetic inventory valuation data; assert owned outcome, exact values and absence of unintended owner writes. Timing alone is not acceptance.

The benchmark compares identity, ownership, exact remaining cost and unit quantity for each cost layer rather than merely total valuation.

# Integration

```text
qualified snapshot and scoped asset change evidence
   ↓
inventory valuation
   ↓
recoverable registry and cutover review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible inventory valuation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `original_operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two equal USD40 layers belong to different scoped inventory owners; a parallel benchmark that exchanges their identity fails its correctness comparison despite unchanged total value USD80.

Apply [A05](../ASSETS-ACCEPTANCE-171.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
