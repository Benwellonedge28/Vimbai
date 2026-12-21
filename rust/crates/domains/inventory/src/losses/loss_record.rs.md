# Ownership

This file owns loss record for inventory.

Exact planned placement: [pinned master](../../INVENTORY-DESIGN.md) at source line 1449; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own physical custody outside scope, payment, independent legal title change or ledger posting.

# Invariants

Planned module, absent at the pin. INVENTORY-DESIGN.md line 1449 specifies src/losses/loss_record.rs.

Required behavior: Track localized exact physical loss and event evidence, independent of financially approved write-off.

Reconciliation rule: The loss observation register records source item identity, exact unit and observed quantity distinct from independently qualified accounting or stock outcomes.

# Integration

```text
authorized stock, ownership or qualified valuation evidence
   ↓
loss record for inventory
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

File-specific proposed acceptance (NotRun): Mock stationery item I1 has observed missing quantity 3, no owner effect receipt; show 3 observed and stock/ledger effect unresolved.

IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-13 (NotRun): Reach a location with damaged stock on an unresolved hold and request disposition. Expected: Do not treat proposed disposition as executed; preserve hold and independently approved proof.


---



### Revision 87: loss record for inventory

**Planned; NotRun.** See [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md), pinned blob `93104efb1ca784effd85c28ae0f28ac6eb5c5ebc`, line 1449.

Track localized exact physical loss and event evidence, independent of financially approved write-off.

Acceptance: IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-13 (NotRun): Reach a location with damaged stock on an unresolved hold and request disposition. Expected: Do not treat proposed disposition as executed; preserve hold and independently approved proof.


## Reconciled prior alias: owner-local archival requirements (NotRun)

<!-- Inventory loss record contract; planned design only, no implementation claimed. -->

### Ownership

This file owns the loss record contract for Inventory `losses`. The planned target `src/losses/loss_record.rs` appears in the pinned master at source line 1449.

### Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

### Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. Carry loss record as an explicit typed record of the losses boundary, retaining its evidence status and original subject

### Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Inventory loss record contract
   ↓
qualified immutable stock adjustments
~~~

### Scalability

No semantic limit is imposed on eligible loss record work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

### Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

### Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

### Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. Check the loss record boundary against the named owner proof.
