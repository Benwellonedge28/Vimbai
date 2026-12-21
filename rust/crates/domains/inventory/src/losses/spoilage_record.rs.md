<!-- Inventory spoilage record contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the spoilage record contract for Inventory `losses`. The planned target `src/losses/spoilage_record.rs` appears in the pinned master at source line 1451.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. Carry spoilage record as an explicit typed record of the losses boundary, retaining its evidence status and original subject

# Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Inventory spoilage record contract
   ↓
qualified immutable stock adjustments
~~~

# Scalability

No semantic limit is imposed on eligible spoilage record work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. Check the spoilage record boundary against the named owner proof.


## Reconciled original archived contract (NotRun)

Original archive path: `rust/crates/domains/inventory/src/losses/spoilage_record.rs.md`. Original archive SHA-256: `5e3c151100ba14c5af39fc2190db7d139e3e166ea2dc648800accb14a7117725`. Exact owning master location: `rust/crates/domains/inventory/INVENTORY-DESIGN.md:1451`. Original named acceptance references: `IC87-08`, `IC87-13`.

**File-specific invariant:** Record a supplied damaged or held stationery stock lot observation against exact lot and source document; keep observed quantity, proposed disposition paperwork, independently reported disposition and any independently verified valuation separate. Neither observed damage nor a request completes a stock transaction or financial recovery.

**Proposed isolated fixture (NotRun):** Fixture lot PAPER-1 has ten documented packs and three reported damaged; externally supplied loss/disposition request has no completion evidence or recovered value. Reader preserves damaged count three and explicitly unresolved disposition/recovery. No stock or financial effects.

No runtime, legal, safety or financial qualification inferred.
