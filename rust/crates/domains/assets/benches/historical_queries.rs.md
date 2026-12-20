<!-- Historical Queries evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical queries contract for Assets `benches`. The pinned owner design declares `benches/historical_queries.rs` at line 855.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

# Invariants

Restore preserves history but not writer authority. Reject switched components or mismatched owner links even if totals and counts remain equal. Use isolated synthetic historical queries data; assert owned outcome, exact values and absence of unintended owner writes. Timing alone is not acceptance.

# Integration

~~~text
qualified snapshot and scoped asset change evidence
   ↓
Historical Queries evidence boundary
   ↓
recoverable registry and cutover review
~~~

# Scalability

No semantic limit is imposed on eligible historical queries work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `original_operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A migration swaps two components of identical value. Block activation; resuming a previously committed asset change by original ID returns one effect. At the historical queries boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Use isolated synthetic historical queries data; assert owned outcome, exact values and absence of unintended owner writes. Compare the independent source result, not an inferred write.
