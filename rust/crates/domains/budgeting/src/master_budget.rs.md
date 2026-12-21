# master_budget.rs design contract

**Contract:** TRUST8-053 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/master_budget.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consolidate qualified components at common cut and valuation basis, net out only documented overlap.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MasterBudgetCoverageIncomplete missing component is not zero. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-053-A1

Components 10 and 15 produce 25. Absent second component leaves master incomplete, not 10. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Verified budget actual and pending observed receipts differ

### Ownership

This file owns plan/actual projection with pending status.

### Does not own

This file does not own spending authority or cash actions.

### Invariants

Legacy uses provided actuals and zero defaults. Qualified monitor includes only same-cut, same-scope owner-supported actual. Pending observation remains separate; missing basis cannot appear on target from a substituted zero.

### Integration

~~~text
Approved plan and qualified actual receipts
   ↓
Verified budget actual and pending observed receipts differ
   ↓
Variance monitoring
~~~

### Scalability

Page each category and surface omissions.

### Determinism

Pin plan, owner evidence and currency cut.

### Resource safety

Keep provisional figures scoped and nonoperative.

### Errors

ActualEvidenceUnqualified, CutMismatch, Incomplete.

### Serialization

Plan edition, exact qualified/pending values and receipts.

### Testing

**Proposed; NotRun.** USD100 budget, 70 qualified and 20 pending reports 70 actual, not 90.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the master budget module surface contract for Budgeting `master_budget`. The planned target `src/master_budget/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 801.

The future planned module rust/crates/domains/budgeting/src/master_budget/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 801.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Projected statements stay distinct from financial actuals. Consolidation and funding references do not create new source transactions. Separate operating vs cash timing and disallow combining currencies without an independently qualified dated rate. Expose declared child interfaces: `budget_dependency_graph.rs`, `component_budget.rs`, `component_dependency.rs`, `component_registry.rs`, `dependency_cycle_detection.rs`, `financial/`, `master_budget.rs`, `master_budget_definition.rs`, `master_budget_execution.rs`, `operating/`, `reconciliation/`. Importing them does not authorize a mutation. Keep the [existing flat module](master_budget.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Distinguish a master-budget proposal edition from its constituent reference revisions and independently observed review result. Existing flat source remains the only runtime owner until a separately reviewed atomic transition preserves public imports and legacy responses. Direct child designs (not source): [budget_dependency_graph.rs.md](master_budget/budget_dependency_graph.rs.md), [component_budget.rs.md](master_budget/component_budget.rs.md), [component_dependency.rs.md](master_budget/component_dependency.rs.md), [component_registry.rs.md](master_budget/component_registry.rs.md), [dependency_cycle_detection.rs.md](master_budget/dependency_cycle_detection.rs.md), [mod.rs.md](master_budget/financial/mod.rs.md), [master_budget.rs.md](master_budget/master_budget.rs.md), [master_budget_definition.rs.md](master_budget/master_budget_definition.rs.md), [master_budget_execution.rs.md](master_budget/master_budget_execution.rs.md), [mod.rs.md](master_budget/operating/mod.rs.md), [mod.rs.md](master_budget/reconciliation/mod.rs.md).

# Integration

```text
qualified component plans and explicit FX/period assumptions
   ↓
master budget module surface
   ↓
projected statements and management review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible master budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ComponentMissing`, `QuoteUnavailable`, `ProjectionCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetComponentId`, `Edition`, `Period`, `Scope`, `OriginalCurrency`, `QuoteRef`, `Amount`, `ProjectionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy master budget M1 rev2 references components C1 rev1 and C2 rev3; review and actual outcomes absent. Compare current and future facade read metadata with both component versions and no implied approval or posted values.


Apply [F](../BUDGETING-ACCEPTANCE-154.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
