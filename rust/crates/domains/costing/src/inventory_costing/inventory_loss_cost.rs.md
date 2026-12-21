# Ownership

This file owns inventory loss cost for costing.

Exact owner placement: `src/inventory_costing/inventory_loss_cost.rs`, pinned master line 1613.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1613 specifies src/inventory_costing/inventory_loss_cost.rs.

Required behavior: Project witnessed loss and verified monetary basis independently of authoritative ledger.

Cost a verified loss notice only with linked owner stock-loss evidence and exact layer basis. Pending incident or estimate remains separate from actual disposition.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
inventory loss cost for costing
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

File-specific proposed acceptance (NotRun): Receive qualified Inventory loss of 2 scoped units at USD4, yielding USD8 candidate cost. Match a USD8 estimate with no loss receipt and report qualified actual unavailable.

Shared scoped acceptance context: [J](../../COSTING-ACCEPTANCE-149.md#j) (NotRun).

Original acceptance context: IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-09 (NotRun): Close month after known Inventory data, with related accounting outcome unknown. Expected: Operational valuation may qualify independently; no posted value or close qualification inferred.


---



### Revision 87: inventory loss cost for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1613.

Project witnessed loss and verified monetary basis independently of authoritative ledger.

Acceptance: IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-09 (NotRun): Close month after known Inventory data, with related accounting outcome unknown. Expected: Operational valuation may qualify independently; no posted value or close qualification inferred.


## Reconciled misplaced design requirements (NotRun)

<!-- Costing inventory loss cost contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the inventory loss cost contract for Costing `inventory_costing`. Planned target `src/inventory_costing/inventory_loss_cost.rs` appears in the pinned master at source line 1613.

## Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

## Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Carry inventory loss cost as a typed input or output of the declared inventory costing contract; do not infer it from a shared label, zero or unrelated owner status.

## Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Costing inventory loss cost contract
   ↓
cost attribution and qualified candidates
~~~

## Scalability

No semantic limit is imposed on legitimate inventory loss cost inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

## Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

## Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

## Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

## Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

## Testing

**Proposed; NotRun.** A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. Separate synthetic fixture: Compare an explicit exact zero inventory loss cost from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
