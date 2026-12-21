<!-- Inventory consumption reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the consumption reconciliation contract for Inventory `reconciliation/movements`. The planned target `src/reconciliation/movements/consumption_reconciliation.rs` appears in the pinned master at source line 1909.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. For consumption reconciliation, bind current stock or source scope, exact quantity and owner evidence. Requested, observed, accepted and posted effects remain independent

# Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Inventory consumption reconciliation contract
   ↓
qualified immutable stock adjustments
~~~

# Scalability

No semantic limit is imposed on eligible consumption reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. Check the consumption reconciliation boundary against the named owner proof.
