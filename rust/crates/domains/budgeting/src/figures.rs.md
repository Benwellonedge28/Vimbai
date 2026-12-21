# figures.rs design contract

**Contract:** TRUST7-065 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/figures.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve exact amount, currency, scenario and provenance for every figure.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetFigureCurrencyMismatch prevents aggregation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-065-A1

Equal digits in two currencies cannot create consolidated value without approved conversion. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Exact budgeting figure admission

### Ownership

This file owns Exact budgeting figure admission as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned shared figures parser returns zero for absent or unreadable rates, while rounded serializes an exact decimal as a fixed two-place display string. Preserve legacy adapters, but a qualified read must carry KnownZero, Absent and Invalid distinctly, plus original precision and field provenance.

### Integration

~~~text
Budgeting owner evidence
   ↓
Exact budgeting figure admission
   ↓
Exact budgeting figure admission consumer with a pinned Book scope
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

**Proposed; NotRun.** With USD100 basis, approved exact string 0 is a known zero factor; absent growth and supplied malformed growth are respectively MissingAssumption and InvalidRate, with no qualified scenario. Exact 0.005 preserves 0.005 for calculations even if presentation displays a rounded value.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the figures module surface contract for Budgeting `figures`. The planned target `src/figures/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 2160.

The future planned module rust/crates/domains/budgeting/src/figures/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 2160.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Expose declared child interfaces: `allocation_residual.rs`, `budget_amount.rs`, `budget_percentage.rs`, `budget_quantity.rs`, `budget_ratio.rs`, `budget_rounding_policy.rs`, `legacy_figures_adapter.rs`, `numerical_validation.rs`, `undefined_ratio.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](figures.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Figure facade metadata preserves exact supplied measure units, source cuts, and observed versus proposed status independently of arithmetic or financial decisions. Preserve existing flat interface until source-compatible atomic migration is independently qualified. Direct child designs (not source): [allocation_residual.rs.md](figures/allocation_residual.rs.md), [budget_amount.rs.md](figures/budget_amount.rs.md), [budget_percentage.rs.md](figures/budget_percentage.rs.md), [budget_quantity.rs.md](figures/budget_quantity.rs.md), [budget_ratio.rs.md](figures/budget_ratio.rs.md), [budget_rounding_policy.rs.md](figures/budget_rounding_policy.rs.md), [legacy_figures_adapter.rs.md](figures/legacy_figures_adapter.rs.md), [numerical_validation.rs.md](figures/numerical_validation.rs.md), [undefined_ratio.rs.md](figures/undefined_ratio.rs.md).

# Integration

```text
qualified planning requests and approved fiscal/Book references
   ↓
figures module surface
   ↓
versioned budget definitions and readers
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible figures module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock figure F1 is supplied as USD5 at cut C2 and F2 as missing amount, both in source revision 1. Compare legacy and planned metadata views for exact typed values, zero/missing distinction and unchanged public import names; no financial effect.


Apply [A](../BUDGETING-ACCEPTANCE-154.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
