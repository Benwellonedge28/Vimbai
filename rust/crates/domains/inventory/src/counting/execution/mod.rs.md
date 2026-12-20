<!-- Counting execution interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped counting execution public surface, including batch_capture.rs, count_confirmation.rs, quantity_capture.rs, serial_capture.rs. The pinned owner design declares `src/counting/execution/mod.rs` at line 1411.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. Expose these mapped children: `batch_capture.rs`, `count_confirmation.rs`, `count_observation.rs`, `movement_during_count.rs`, `quantity_capture.rs`, `serial_capture.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Counting execution interface boundary
   ↓
qualified immutable stock adjustments
~~~

# Scalability

No semantic limit is imposed on eligible counting / execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. For counting execution, use the following isolated fixture assertion: Import the named documented public surface for batch_capture.rs, count_confirmation.rs, quantity_capture.rs, serial_capture.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
