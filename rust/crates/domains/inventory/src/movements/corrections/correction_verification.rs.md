<!-- Inventory correction verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the correction verification contract for Inventory `movements/corrections`. The planned target `src/movements/corrections/correction_verification.rs` appears in the pinned master at source line 704.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. Link qualified correction verification to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation.

# Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Inventory correction verification contract
   ↓
qualified immutable stock adjustments
~~~

# Scalability

No semantic limit is imposed on eligible correction verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. Verify the correction verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
