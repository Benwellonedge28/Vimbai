<!-- Src Reconciliation Movements module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named movements module interfaces, including `consumption_reconciliation.rs`, `issue_reconciliation.rs`, `production_reconciliation.rs`, `receipt_reconciliation.rs`, `transfer_reconciliation.rs`. The pinned owner design declares `src/reconciliation/movements/mod.rs` at line 1905.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. Expose these mapped children: `consumption_reconciliation.rs`, `issue_reconciliation.rs`, `production_reconciliation.rs`, `receipt_reconciliation.rs`, `transfer_reconciliation.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `consumption_reconciliation.rs`, `issue_reconciliation.rs`, `production_reconciliation.rs`, `receipt_reconciliation.rs`, `transfer_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Src Reconciliation Movements module boundary
   ↓
qualified immutable stock adjustments
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation / movements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. In a synthetic composition fixture, import each previously qualified child (`consumption_reconciliation.rs`, `issue_reconciliation.rs`, `production_reconciliation.rs`, `receipt_reconciliation.rs`, `transfer_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
