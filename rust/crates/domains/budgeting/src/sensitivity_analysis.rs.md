# sensitivity_analysis.rs design contract

**Contract:** TRUST8-056 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/sensitivity_analysis.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Change one named assumption, pin baseline and all other inputs and record exact delta.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SensitivityInputsDrift prevents single-variable claim. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-056-A1

Rate moves by 2 at exact quantity 3, delta 6; multiple changed inputs invalidate claim. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Sensitivity coefficient provenance

### Ownership

This file owns Sensitivity coefficient provenance as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

The legacy adapter chooses sensitivity from substrings in the display name; qualified sensitivity requires a typed variable and explicitly versioned coefficient, and renaming preserves variable identity.

### Integration

~~~text
Budgeting owner evidence
   ↓
Sensitivity coefficient provenance
   ↓
Sensitivity coefficient provenance consumer with a pinned Book scope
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

**Proposed; NotRun.** Base USD100, revenue-labelled variable and 10% step gives USD106 in the legacy profit estimate. Rename the same qualified variable: no effect; remove its coefficient: unresolved rather than adopting the display-name fallback.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the sensitivity analysis module surface contract for Budgeting `sensitivity_analysis`. The planned target `src/sensitivity_analysis/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 1997.

The future planned module rust/crates/domains/budgeting/src/sensitivity_analysis/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 1997.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Expose declared child interfaces: `methods/`, `results/`, `sensitivity_analysis.rs`, `sensitivity_baseline.rs`, `sensitivity_range.rs`, `sensitivity_request.rs`, `sensitivity_step.rs`, `sensitivity_target.rs`, `sensitivity_variable.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](sensitivity_analysis.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The planned facade carries externally supplied hypothetical perturbation/analysis-result record references, original scenario cut and explicit simulation classification; no forecasting method or financial recommendation. Existing flat source and public imports remain authoritative until independently qualified atomic migration. Direct child designs (not source): [mod.rs.md](sensitivity_analysis/methods/mod.rs.md), [mod.rs.md](sensitivity_analysis/results/mod.rs.md), [sensitivity_analysis.rs.md](sensitivity_analysis/sensitivity_analysis.rs.md), [sensitivity_baseline.rs.md](sensitivity_analysis/sensitivity_baseline.rs.md), [sensitivity_range.rs.md](sensitivity_analysis/sensitivity_range.rs.md), [sensitivity_request.rs.md](sensitivity_analysis/sensitivity_request.rs.md), [sensitivity_step.rs.md](sensitivity_analysis/sensitivity_step.rs.md), [sensitivity_target.rs.md](sensitivity_analysis/sensitivity_target.rs.md), [sensitivity_variable.rs.md](sensitivity_analysis/sensitivity_variable.rs.md).

# Integration

```text
approved scenario inputs and pure calculation owners
   ↓
sensitivity analysis module surface
   ↓
budget projections and decision review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible sensitivity analysis module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy analysis descriptor H1 references scenario S1 revision 2 and supplied result R2 marked hypothetical, observed result absent. Compare existing and expected future descriptor view and import names, preserve hypothetical/actual distinction, no runtime effects.


Apply [E](../BUDGETING-ACCEPTANCE-154.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
