<!-- Src Continuous Processing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accrual_calculation.rs`, `catch_up.rs`, `due_effects.rs`, `incremental_measurement.rs`, `processing_watermark.rs`, `projection_freshness.rs`, `recomputation.rs`. The pinned owner design declares `src/continuous_processing/mod.rs` at line 708.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Restore preserves history but not writer authority. Reject switched components or mismatched owner links even if totals and counts remain equal. Expose the mapped local interfaces: `accrual_calculation.rs`, `catch_up.rs`, `due_effects.rs`, `incremental_measurement.rs`, `processing_watermark.rs`, `projection_freshness.rs`, `recomputation.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `accrual_calculation.rs`, `catch_up.rs`, `due_effects.rs`, `incremental_measurement.rs`, `processing_watermark.rs`, `projection_freshness.rs`, `recomputation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified snapshot and scoped asset change evidence
   ↓
Src Continuous Processing interface composition
   ↓
recoverable registry and cutover review
~~~

# Scalability

No semantic limit is imposed on eligible continuous processing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `original_operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A migration swaps two components of identical value. Block activation; resuming a previously committed asset change by original ID returns one effect. For this module, compare closure over `accrual_calculation.rs`, `catch_up.rs`, `due_effects.rs`, `incremental_measurement.rs`, `processing_watermark.rs`, `projection_freshness.rs`, `recomputation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
