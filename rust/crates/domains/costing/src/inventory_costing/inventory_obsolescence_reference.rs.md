# Ownership

This file owns inventory obsolescence reference for costing.

Exact owner placement: `src/inventory_costing/inventory_obsolescence_reference.rs`, pinned master line 1612.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1612 specifies src/inventory_costing/inventory_obsolescence_reference.rs.

Required behavior: Reference approved net realizable value or other applicable measurement, not financial posting itself.

Carry independently qualified owner assessment revision and financial recognition status separately; Costing does not make an obsolescence determination or post a write-down.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
inventory obsolescence reference for costing
   ↓
authorized cost attribution or valuation consumer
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

File-specific proposed acceptance (NotRun): An approved assessment estimates USD15 coverage for L1 with write-down not posted. Report assessed Costing basis USD15 and explicit unposted state. An equal posted adjustment from another lot must not change it.

Shared scoped acceptance context: [R](../../COSTING-ACCEPTANCE-149.md#r) (NotRun).

Original acceptance context: IC87-07 (NotRun): Write down lot from USD 100 to USD 70; later qualified recoverable value 110. Expected: Candidate reversal must not exceed applicable prior 30, under independently approved policy and ledger receipts. IC87-14 (NotRun): Amend freight cost after a cost period closes. Expected: Retain old snapshot and propose linked authorized correction; no silent revaluation of closed record.


---



### Revision 87: inventory obsolescence reference for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1612.

Reference approved net realizable value or other applicable measurement, not financial posting itself.

Acceptance: IC87-07 (NotRun): Write down lot from USD 100 to USD 70; later qualified recoverable value 110. Expected: Candidate reversal must not exceed applicable prior 30, under independently approved policy and ledger receipts. IC87-14 (NotRun): Amend freight cost after a cost period closes. Expected: Retain old snapshot and propose linked authorized correction; no silent revaluation of closed record.


## Reconciled misplaced design requirements (NotRun)

<!-- Costing inventory obsolescence reference contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the inventory obsolescence reference contract for Costing `inventory_costing`. Planned target `src/inventory_costing/inventory_obsolescence_reference.rs` appears in the pinned master at source line 1612.

## Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

## Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Inventory obsolescence reference binds the authoritative owner, stable source ID and exact revision. Keep unqualified, provisional and durable evidence distinct.

## Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Costing inventory obsolescence reference contract
   ↓
cost attribution and qualified candidates
~~~

## Scalability

No semantic limit is imposed on legitimate inventory obsolescence reference inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

## Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

## Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

## Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

## Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

## Testing

**Proposed; NotRun.** A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. Separate synthetic fixture: Reuse the display label of inventory obsolescence reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
