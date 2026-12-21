<!-- Assets incremental measurement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the incremental measurement contract for Assets `continuous_processing`. The planned target `src/continuous_processing/incremental_measurement.rs` appears in the pinned master at source line 709.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Restore preserves history but not writer authority. Reject switched components or mismatched owner links even if totals and counts remain equal. For incremental measurement, pin method, inputs, exact units, cutoff and provenance. Keep observed facts, assumptions and calculations distinct, and reject missing or incompatible inputs.

# Integration

~~~text
qualified snapshot and scoped asset change evidence
   ↓
Assets incremental measurement contract
   ↓
recoverable registry and cutover review
~~~

# Scalability

No semantic limit is imposed on eligible incremental measurement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `original_operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A migration swaps two components of identical value. Block activation; resuming a previously committed asset change by original ID returns one effect. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for incremental measurement from another Book or owner revision. The current incremental measurement evidence must not qualify, even with equal values; neither record is rewritten.
