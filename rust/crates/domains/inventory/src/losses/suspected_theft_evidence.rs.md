<!-- Inventory suspected theft evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the suspected theft evidence contract for Inventory `losses`. The planned target `src/losses/suspected_theft_evidence.rs` appears in the pinned master at source line 1454.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. Link qualified suspected theft evidence to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation.

# Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Inventory suspected theft evidence contract
   ↓
qualified immutable stock adjustments
~~~

# Scalability

No semantic limit is imposed on eligible suspected theft evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. Verify the suspected theft evidence result tracks its own scoped evidence; an unavailable owner result stays unresolved.

## Placement boundary clarification (NotRun)

The losses boundary retains an independently reported discrepancy observation for ordinary stock records rather than a stock adjustment or accusation. Only an opaque separately reviewed evidence pointer is exposed; it cannot identify an offender, infer intent or trigger claims or accounting changes.

**Proposed synthetic fixture (NotRun):** Synthetic stationery lot L has recorded count discrepancy and external review-note ID with no finding. Reader reports discrepancy observation and review pending, no theft conclusion or inventory mutation.


## Reconciled original archived contract (NotRun)

Original archive path: `rust/crates/domains/inventory/src/losses/suspected_theft_evidence.rs.md`. Original archive SHA-256: `fe4c350af9989595707585879197c053b6e2e6c886ade0ff79240378eaf29e3a`. Exact owning master location: `rust/crates/domains/inventory/INVENTORY-DESIGN.md:1454`. Original named acceptance references: `IC87-08`, `IC87-16`.

**File-specific invariant:** A stationery short-count record may link an opaque protected evidence-reference without identifying people or inferring culpability; separate quantity observation and independently provided value/review information. Exposed summary contains approved aggregates and coverage status only, not underlying protected evidence or source price schedule. Record does not initiate adverse decisions or stock, payment or accounting changes.

**Proposed isolated fixture (NotRun):** Fixture anonymous paper lot L has reported shortage two, unresolved independent value and opaque review-document pointer; summary allowed to show count only excludes evidence pointer and unresolved value remains unknown, not zero. No person inference, allegation or operation.

No runtime, legal, safety or financial qualification inferred.
