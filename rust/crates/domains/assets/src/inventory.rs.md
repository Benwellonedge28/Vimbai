# inventory.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

**Moved on 2026-12-27 to `crates/calculations/performance_measures/src/inventory.rs`.** The file here was a second copy that nothing used. The address
`inventory-valuation` has always been answered by the other one, with the same three ways to value stock: first in first out, last in first out and the weighted
average. Stock on the shelves belongs to Inventory, not to Assets.

**Contract:** TRUST8-044 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/inventory.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Represent asset-owned inventory interfaces without duplicating Catalogue or Costing; bind exact measurement unit, cut and scope.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InventoryAssetEvidenceIncomplete prevents assumed current valuation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-044-A1

Known quantity with absent approved cost value cannot produce certified financial total. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Qualify purchase lots before valuation

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `77c955ec1df552491d583cafdcb2c4235c9e56d1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Stock owner attests custody; Assets compatibility valuation

**Typed input and preconditions:** BookScope, InventoryCut, acquired quantities/unit, acquisition cost and method revision; pinned has FIFO/LIFO/weighted average computational views..

**Required result:** Attach official acquired lot and exact source quantity evidence to new qualified result, independent from tax or posting.

**Failure/no-effect boundary:** Quarantine or unauthenticated receipt cannot be included in eligible lot basis.

**Acceptance cases (NotRun):**

- B114-16-A: Replay both eligible lots retains exact quantities and prices.
- B114-16-B: Unreleased quarantine cannot silently move to sellable valuation.


## Reconciled implementation contract: Historical valuation and exact stock ownership evidence

### Ownership

This file owns Inventory valuation projection using qualified layers, unit and ownership evidence.

### Does not own

This file does not own Inventory acceptance, custody change, selling, warehouse operations or ledger posting.

### Invariants

Pinned inventory_valuation uses floating purchase quantities/costs and sorts by date only. Keep legacy display, but protected valuation requires exact units and currency, a stable layer tie-breaker, and owned evidence; supplier-owned custody remains outside the owned result.

### Integration

~~~text
Inventory layer and Assets ownership evidence
   ↓
Historical valuation and exact stock ownership evidence
   ↓
Asset valuation projection reader
~~~

### Scalability

Require bounded streams and stable layer order before accumulation

### Determinism

Pin as-of cut and order equal dates by owner sequence then stable reference

### Resource safety

Never silently coerce a lossy or incomplete layer into exact owned inputs

### Errors

InsufficientLayers, UnqualifiedOwnership, QuantityPrecisionLoss or CurrencyMismatch with no asset mutation

### Serialization

Retain layer IDs, unit/currency, quantities, exact amounts and ownership revision

### Testing

**Proposed; NotRun.** Same date opening 1 unit costing USD4 versus admitted new layer 1 unit costing USD6 preserves owner ordering for FIFO; supplier-owned third unit with same serial stays outside owned totals even if its price is equal.


## Reconciled future split — documentation only (NotRun)

Pinned active flat source `rust/crates/domains/assets/src/inventory.rs` remains sole present module. No source relocation or parallel module is authorized. Preserve existing exports and all predecessor bytes.

Exact plan: [rust/crates/domains/assets/ASSETS-DESIGN.md:500](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/assets/ASSETS-DESIGN.md#L500).

Keep reported valuation basis and cost-layer descriptors distinct from physical stock, movement and Accounting owner outcomes.

Exact verified immediate companions: `rust/crates/domains/assets/src/inventory/acquisition_cost.rs.md`, `rust/crates/domains/assets/src/inventory/conversion_cost.rs.md`, `rust/crates/domains/assets/src/inventory/cost_layers.rs.md`, `rust/crates/domains/assets/src/inventory/cost_of_goods_sold.rs.md`, `rust/crates/domains/assets/src/inventory/methods/mod.rs.md`, `rust/crates/domains/assets/src/inventory/negative_stock_policy.rs.md`, `rust/crates/domains/assets/src/inventory/opening_inventory.rs.md`, `rust/crates/domains/assets/src/inventory/overhead_allocation.rs.md`, `rust/crates/domains/assets/src/inventory/realizable_value/mod.rs.md`, `rust/crates/domains/assets/src/inventory/valuation_engine.rs.md`, `rust/crates/domains/assets/src/inventory/valuation_reconciliation.rs.md`.

Original acceptance trace: `rust/crates/domains/assets/ASSETS-ACCEPTANCE-171.md#a03`. Proposed isolated acceptance (NotRun): Two fictional inventory valuation records share total but different lot/cut identifiers, one lacks stock reconciliation reference. Reader preserves metadata without stock or ledger mutation.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the inventory module surface contract for Assets `inventory`. The planned target `src/inventory/mod.rs` appears in the [pinned master](../ASSETS-DESIGN.md) at source line 500.

### Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

### Invariants

Physical transfer, maintenance status, sale, verified proceeds and derecognition are independently evidenced. Inventory ownership remains separate. Expose the mapped local interfaces: `acquisition_cost.rs`, `conversion_cost.rs`, `cost_layers.rs`, `cost_of_goods_sold.rs`, `methods/`, `negative_stock_policy.rs`, `opening_inventory.rs`, `overhead_allocation.rs`, `realizable_value/`, `valuation_engine.rs`, `valuation_reconciliation.rs`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](../../../calculations/performance_measures/src/inventory.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized physical action and owner handoff evidence
   ↓
inventory module surface
   ↓
asset status and disposition reconciliation
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible inventory module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `PhysicalEventUnverified`, `ExitUnqualified`, `ProceedsUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `asset_id`, `estate_ref`, `physical_event_ref`, `settlement_ref`, `disposal_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [A03](../ASSETS-ACCEPTANCE-171.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
