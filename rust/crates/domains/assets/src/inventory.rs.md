# inventory.rs design contract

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
