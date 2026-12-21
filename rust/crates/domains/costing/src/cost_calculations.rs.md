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


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the cost calculations module surface contract for Costing `cost_calculations`. Planned target `src/cost_calculations/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 1848.

Future planned module rust/crates/domains/costing/src/cost_calculations/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 1848.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Select a versioned registered formula by method and supply typed inputs. Vimbai Cost Accounting owns pure algorithms; a domain wrapper cannot implement competing formulas or turn a legacy float into authoritative exact output. Declare only these mapped child interfaces: `calculation_context.rs`, `calculation_execution.rs`, `calculation_input.rs`, `calculation_method_reference.rs`, `calculation_output.rs`, `calculation_reconciliation.rs`, `calculation_registry.rs`, `calculation_snapshot.rs`, `calculation_trace.rs`, `calculation_validation.rs`, `calculation_version.rs`, `cost_calculation_request.rs`, `cost_calculation_result.rs`. Registration does not execute work. The [current flat Rust module](cost_calculations.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/cost_calculations/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat calculations source remains active; planned direct children describe supplied pure-calculation inputs and outputs rather than independently committing domain results. Exact direct child designs: `calculation_context.rs.md`, `calculation_execution.rs.md`, `calculation_input.rs.md`, `calculation_method_reference.rs.md`, `calculation_output.rs.md`, `calculation_reconciliation.rs.md`, `calculation_registry.rs.md`, `calculation_snapshot.rs.md`, `calculation_trace.rs.md`, `calculation_validation.rs.md`, `calculation_version.rs.md`, `cost_calculation_request.rs.md`, `cost_calculation_result.rs.md`.

# Integration

```text
current Costing request and approved calculation adapter
   ↓
cost calculations module surface
   ↓
calculation result review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate cost calculations module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`MethodUnavailable`, `UnsupportedPrecision`, `UnqualifiedOutput`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `MethodId`, `MethodEdition`, `InputEvidence`, `ExactInputs`, `Currency`, `Dimension`, `ResultKind`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture Q1 lacks calculation result while Q2 returns exact zero; thirteen direct children preserve each outcome and unchanged existing imports.

Use [X](../COSTING-ACCEPTANCE-149.md#x) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
