# Ownership

This file owns loss reconciliation for inventory.

Exact planned placement: [pinned master](../../INVENTORY-DESIGN.md) at source line 1457; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own physical custody outside scope, payment, independent legal title change or ledger posting.

# Invariants

Planned module, absent at the pin. INVENTORY-DESIGN.md line 1457 specifies src/losses/loss_reconciliation.rs.

Required behavior: Compare exact witnessed and applied loss separately from Accounting and insurer outcomes.

Reconciliation rule: A reconciliation descriptor preserves independently supplied loss observations and related receipt references; equal counts without matching source identity do not prove reconciliation.

# Integration

```text
authorized stock, ownership or qualified valuation evidence
   ↓
loss reconciliation for inventory
   ↓
authorized inventory, Costing or Accounting consumer
```

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

Historical case `IC87-08` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1913; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Two mock loss observations show 3 items each but IDs L1 and L2, only L1 has a receipt; read L1 matched and L2 unresolved.

IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-09 (NotRun): Close month after known Inventory data, with related accounting outcome unknown. Expected: Operational valuation may qualify independently; no posted value or close qualification inferred.


---



### Revision 87: loss reconciliation for inventory

**Planned; NotRun.** See [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md), pinned blob `93104efb1ca784effd85c28ae0f28ac6eb5c5ebc`, line 1457.

Compare exact witnessed and applied loss separately from Accounting and insurer outcomes.

Acceptance: IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-09 (NotRun): Close month after known Inventory data, with related accounting outcome unknown. Expected: Operational valuation may qualify independently; no posted value or close qualification inferred.


## Reconciled prior alias: owner-local archival requirements (NotRun)

<!-- Inventory loss reconciliation contract; planned design only, no implementation claimed. -->

### Ownership

This file owns the loss reconciliation contract for Inventory `losses`. The planned target `src/losses/loss_reconciliation.rs` appears in the pinned master at source line 1457.

### Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

### Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. For loss reconciliation, reconcile exact original references and amounts by cutoff; mismatched linkage or unexplained residual remains independently visible.

### Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Inventory loss reconciliation contract
   ↓
qualified immutable stock adjustments
~~~

### Scalability

No semantic limit is imposed on eligible loss reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. Verify the loss reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
