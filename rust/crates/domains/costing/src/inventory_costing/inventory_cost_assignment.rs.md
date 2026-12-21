# Ownership

This file owns inventory cost assignment for costing.

Exact owner placement: `src/inventory_costing/inventory_cost_assignment.rs`, pinned master line 1607.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1607 specifies src/inventory_costing/inventory_cost_assignment.rs.

Required behavior: Conserve eligible native basis among destination lots using approved immutable profile.

Consume the Inventory owner's exact selected-layer attribution and assign the eligible amount once; Costing must not choose another physical valuation layer based on totals.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
inventory cost assignment for costing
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

File-specific proposed acceptance (NotRun): Consume 6 from layers lot A 5×USD2 and lot B 5×USD3 per owner selection. Expect USD13 with precise witnesses, not USD12/18 or auto-repick under another scoped lot.

Shared scoped acceptance context: [G](../../COSTING-ACCEPTANCE-149.md#g) (NotRun).

Original acceptance context: IC87-02 (NotRun): Consume 6 under authorized FIFO from 5 at USD 2 and then 5 at USD 3. Expected: Consumption USD 13, closing 4 units USD 12; method label alone cannot qualify. IC87-06 (NotRun): Allocate USD 10 ancillary cost to three equal eligible native portions. Expected: Apply declared stable cent rounding conserving 10; exact scopes retained.


---



### Revision 87: inventory cost assignment for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1607.

Conserve eligible native basis among destination lots using approved immutable profile.

Acceptance: IC87-02 (NotRun): Consume 6 under authorized FIFO from 5 at USD 2 and then 5 at USD 3. Expected: Consumption USD 13, closing 4 units USD 12; method label alone cannot qualify. IC87-06 (NotRun): Allocate USD 10 ancillary cost to three equal eligible native portions. Expected: Apply declared stable cent rounding conserving 10; exact scopes retained.


## Reconciled misplaced design requirements (NotRun)

<!-- Costing inventory cost assignment contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the inventory cost assignment contract for Costing `inventory_costing`. Planned target `src/inventory_costing/inventory_cost_assignment.rs` appears in the pinned master at source line 1607.

## Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

## Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Carry inventory cost assignment as a typed input or output of the declared inventory costing contract; do not infer it from a shared label, zero or unrelated owner status.

## Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Costing inventory cost assignment contract
   ↓
cost attribution and qualified candidates
~~~

## Scalability

No semantic limit is imposed on legitimate inventory cost assignment inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

## Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

## Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

## Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

## Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

## Testing

**Proposed; NotRun.** A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. Separate synthetic fixture: Compare an explicit exact zero inventory cost assignment from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
