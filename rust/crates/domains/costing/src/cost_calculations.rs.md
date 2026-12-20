# cost_calculations.rs design contract

**Contract:** TRUST8-060 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/cost_calculations.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pass exact typed bounded operands and allocation policy to calculation owner. Keep source costs and provenance in Costing.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CostCalculationContextMissing refuses incomparable inputs. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-060-A1

Equal displayed amounts with different currencies cannot aggregate without qualified FX basis. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Reconcile historical components with recorded totals

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a5f3f26a3b9ce5b6521ca3d2b40e28177a67a6ad`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing owner

**Typed input and preconditions:** Book, stable CostCalculationId, ProductOrProcessRef, components revision and method; pinned shared record implementation and recomputed breakdown..

**Required result:** Preserve original stored total and recomputed exact value as distinct observations; only matched basis qualifies.

**Failure/no-effect boundary:** No silent correction or company-only legacy response promoted to validated Book scope.

**Acceptance cases (NotRun):**

- B113-19-A: Admitted exact components preserve smallest decimal digit.
- B113-19-B: Mismatched historic total stays visible separately and blocks qualified calculation.


## Reconciled implementation contract: Qualified unit-cost quantity

### Ownership

This file owns Qualified unit-cost quantity as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy create normalizes absent or nonpositive integer quantities to one and projects six decimals; preserve the compatibility view, but a protected result requires a positive explicitly qualified quantity with UOM. Keep exact component sum and derivation lineage.

### Integration

~~~text
Costing owner evidence
   ↓
Qualified unit-cost quantity
   ↓
Qualified unit-cost quantity consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** USD12 and quantity zero may display USD12 in the legacy response; the qualified view returns InvalidQuantity and emits no recognized cost. Quantity 3 with qualified unit evidence gives USD4.
