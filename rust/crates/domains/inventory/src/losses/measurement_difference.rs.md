# Ownership

This file owns measurement difference for inventory.

Exact planned placement: [pinned master](../../INVENTORY-DESIGN.md) at source line 1455; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own physical custody outside scope, payment, independent legal title change or ledger posting.

# Invariants

Planned module, absent at the pin. INVENTORY-DESIGN.md line 1455 specifies src/losses/measurement_difference.rs.

Required behavior: Separate measurement variance and bona fide loss with independent coverage proof.

Reconciliation rule: A measurement comparison observation retains original measured and expected descriptor IDs, exact units and difference evidence independently without modifying stock.

# Integration

```text
authorized stock, ownership or qualified valuation evidence
   ↓
measurement difference for inventory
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

File-specific proposed acceptance (NotRun): Toy stationery count descriptors report expected 10 and observed 9 items, no adjustment receipt; read both values and no stock mutation.

IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-11 (NotRun): Pass a complete measured zero cost and then omit cost evidence entirely. Expected: Return known zero versus incomplete cost distinctly.


---



### Revision 87: measurement difference for inventory

**Planned; NotRun.** See [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md), pinned blob `93104efb1ca784effd85c28ae0f28ac6eb5c5ebc`, line 1455.

Separate measurement variance and bona fide loss with independent coverage proof.

Acceptance: IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-11 (NotRun): Pass a complete measured zero cost and then omit cost evidence entirely. Expected: Return known zero versus incomplete cost distinctly.


## Reconciled prior alias: owner-local archival requirements (NotRun)

<!-- Inventory measurement difference contract; planned design only, no implementation claimed. -->

### Ownership

This file owns the measurement difference contract for Inventory `losses`. The planned target `src/losses/measurement_difference.rs` appears in the pinned master at source line 1455.

### Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

### Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. Carry measurement difference as an explicit typed record of the losses boundary, retaining its evidence status and original subject.

### Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Inventory measurement difference contract
   ↓
qualified immutable stock adjustments
~~~

### Scalability

No semantic limit is imposed on eligible measurement difference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. Verify the measurement difference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
