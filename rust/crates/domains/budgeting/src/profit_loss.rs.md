# profit_loss.rs design contract

**Contract:** TRUST8-054 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/profit_loss.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Model exact forecast income and costs at aligned scope without labelling outcomes actual.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetPeriodBasisMismatch precludes comparability. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-054-A1

Modeled 100 less 30 gives 70 and no ledger change. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Projected profit baseline comparison

### Ownership

This file owns Projected profit baseline comparison as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy net income comparison uses absolute prior income and emits display zero for a zero denominator; qualified projection preserves signed exact difference, typed missing and undefined denominator separately.

### Integration

~~~text
Budgeting owner evidence
   ↓
Projected profit baseline comparison
   ↓
Projected profit baseline comparison consumer with a pinned Book scope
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

**Proposed; NotRun.** Prior −USD50, current USD10 yields +USD60 and +120% on an absolute denominator. Prior exact zero yields +USD10 and undefined percentage, while missing prior gives unresolved comparison.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the profit loss module surface contract for Budgeting `profit_loss`. The planned target `src/profit_loss/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 869.

The future planned module rust/crates/domains/budgeting/src/profit_loss/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 869.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Projected statements stay distinct from financial actuals. Consolidation and funding references do not create new source transactions. Separate operating vs cash timing and disallow combining currencies without an independently qualified dated rate. Expose declared child interfaces: `budgeted_profit_loss.rs`, `cost_of_sales_projection.rs`, `depreciation_reference.rs`, `financing_cost_reference.rs`, `gross_profit_projection.rs`, `legacy_profit_loss_adapter.rs`, `margin_projection.rs`, `net_profit_projection.rs`, `operating_expense_projection.rs`, `operating_profit_projection.rs`, `profit_loss_comparison.rs`, `projected_profit_loss.rs`, `revenue_projection.rs`, `tax_projection_reference.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](profit_loss.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The planned facade preserves supplied profit/loss projection reference, exact source cut and forecast versus observed classification separately; it does not calculate recognition or post. Existing flat source remains authoritative until compatibility-tested migration. Direct child designs (not source): [budgeted_profit_loss.rs.md](profit_loss/budgeted_profit_loss.rs.md), [cost_of_sales_projection.rs.md](profit_loss/cost_of_sales_projection.rs.md), [depreciation_reference.rs.md](profit_loss/depreciation_reference.rs.md), [financing_cost_reference.rs.md](profit_loss/financing_cost_reference.rs.md), [gross_profit_projection.rs.md](profit_loss/gross_profit_projection.rs.md), [legacy_profit_loss_adapter.rs.md](profit_loss/legacy_profit_loss_adapter.rs.md), [margin_projection.rs.md](profit_loss/margin_projection.rs.md), [net_profit_projection.rs.md](profit_loss/net_profit_projection.rs.md), [operating_expense_projection.rs.md](profit_loss/operating_expense_projection.rs.md), [operating_profit_projection.rs.md](profit_loss/operating_profit_projection.rs.md), [profit_loss_comparison.rs.md](profit_loss/profit_loss_comparison.rs.md), [projected_profit_loss.rs.md](profit_loss/projected_profit_loss.rs.md), [revenue_projection.rs.md](profit_loss/revenue_projection.rs.md), [tax_projection_reference.rs.md](profit_loss/tax_projection_reference.rs.md).

# Integration

```text
qualified component plans and explicit FX/period assumptions
   ↓
profit loss module surface
   ↓
projected statements and management review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible profit loss module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ComponentMissing`, `QuoteUnavailable`, `ProjectionCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetComponentId`, `Edition`, `Period`, `Scope`, `OriginalCurrency`, `QuoteRef`, `Amount`, `ProjectionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy budget report links projection R1 and observed result R2 from distinct source cuts. Verify both references and labels separately in present and future facade fixture, no conversion of projection into ledger-backed actual, no runtime mutation.


Apply [F](../BUDGETING-ACCEPTANCE-154.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
