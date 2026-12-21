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


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the absorption module surface contract for Costing `absorption`. Planned target `src/absorption/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 975.

Future planned module rust/crates/domains/costing/src/absorption/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 975.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Keep denominator unit, actual and practical capacity, rate revision and exact amount together. Zero capacity is not a zero rate; a true zero numerator over positive capacity can produce zero. Fixed overhead treatment depends on the selected method and never mutates source costs. Declare only these mapped child interfaces: `absorption_cost_snapshot.rs`, `absorption_costing_policy.rs`, `absorption_costing_request.rs`, `absorption_costing_result.rs`, `absorption_reconciliation.rs`, `fixed_production_overhead.rs`, `historical_product_cost.rs`, `inventory_cost_candidate.rs`, `normal_capacity_reference.rs`, `product_cost_record.rs`, `product_cost_registry.rs`, `variable_production_overhead.rs`. Registration does not execute work. The [current flat Rust module](absorption.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/absorption/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat absorption source remains the active root; planned facade records input basis, rate evidence and output allocation identity, preserving prior confirmed amount until independently qualified. Exact direct child designs: `absorption_cost_snapshot.rs.md`, `absorption_costing_policy.rs.md`, `absorption_costing_request.rs.md`, `absorption_costing_result.rs.md`, `absorption_reconciliation.rs.md`, `fixed_production_overhead.rs.md`, `historical_product_cost.rs.md`, `inventory_cost_candidate.rs.md`, `normal_capacity_reference.rs.md`, `product_cost_record.rs.md`, `product_cost_registry.rs.md`, `variable_production_overhead.rs.md`.

# Integration

```text
cost pool and capacity/currency evidence
   ↓
absorption module surface
   ↓
qualified costing snapshots
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate absorption module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedRate`, `IncompatibleUnit`, `UnqualifiedCapacity`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolId`, `CapacityObservation`, `CapacityUnit`, `MethodRevision`, `ExactRate`, `AbsorbedAmount`, `Variance`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture A1 supplied absorption result differs from proposal A2; twelve direct child contracts preserve exact amount and basis evidence without replacing prior confirmed result.

Use [F](../COSTING-ACCEPTANCE-149.md#f) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
