<!-- Opening balance; planned design only, no implementation claimed. -->

# Ownership

This file owns the opening balance contract for Inventory `movements/types`. The pinned owner design declares `src/movements/types/opening_balance.rs` at line 679.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. Carry opening balance as an explicit typed record of the movements / types boundary, retaining its evidence status and original subject.

# Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Opening balance
   ↓
qualified immutable stock adjustments
~~~

# Scalability

No semantic limit is imposed on eligible opening balance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. For opening balance, run the following synthetic assertion without contacting real owners or providers: Omit the matching acceptance from a dispatched-and-accepted fixture. The result retains dispatch as qualified evidence without implying stock acceptance, title or accounting posting.
