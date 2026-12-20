# absorption.rs design contract

**Contract:** TRUST8-058 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/absorption.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind approved exact cost pool and admitted driver units before calculating rate; preserve undistributed remainder.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CostDriverBaseInvalid refuses unsupported or zero denominator. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-058-A1

12 for 3 units gives 4 and 0 units gives no rate. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Bind derived valuation to stock cut

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `aaca6adc4b80c3ff6e5c3beaebc91ddeadaffa1c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing pure derivation and Inventory owner evidence

**Typed input and preconditions:** BookId, ProductId, CostRevision, InventoryCut and typed available quantity; pinned cost and valuation endpoints read records..

**Required result:** Compute exact derived valuation on comparable basis with evidence; confirmed COGS requires distinct qualified owner result.

**Failure/no-effect boundary:** Latest cost does not certify inventory, period cut or booked COGS.

**Acceptance cases (NotRun):**

- B113-17-A: Three eligible units at USD2.50 gives derived USD7.50.
- B113-17-B: Wrong cut for same product remains unqualified without implicit rate substitution.


## Stock cost view uses accepted units only

### Ownership

This file owns valuation evidence from qualified owner quantities.

### Does not own

This file does not own owning Inventory or Ledger effects.

### Invariants

Legacy latest cost × reported closing stock is compatibility. Qualified valuation binds accepted quantity in exact scope and cutoff with qualified cost edition. Held or dispatched are not accepted; incomplete input retains provisional cost view and no accounting effect.

### Integration

~~~text
Qualified Inventory receipt quantity and cost basis
   ↓
Stock cost view uses accepted units only
   ↓
Valuation and Accounting input
~~~

### Scalability

Page stable product/site coverage.

### Determinism

Pin receipt lineage, unit and rate edition.

### Resource safety

Exact Money, no owner-data mutation.

### Errors

QuantityUnverified, ValuationEditionMismatch, CoverageIncomplete.

### Serialization

Receipt, product/site and exact quantity/cost provenance.

### Testing

**Proposed; NotRun.** 10 dispatched, 7 accepted × USD2 gives USD14 eligible; no stock/journal write.
