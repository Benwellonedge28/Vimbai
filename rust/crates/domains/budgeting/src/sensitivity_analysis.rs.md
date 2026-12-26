# sensitivity_analysis.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

How far a target moves with each variable.

| Rule | Where it is tested |
| --- | --- |
| A step that is not an amount is refused | Not tested in this file |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/sensitivity_analysis.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/sensitivity_analysis/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:1997`). The current flat module remains the single active implementation. Current source SHA-256: `7d6b4ffb93f902bd0fdb7b540f2af2cd52754556bc684201685910ef38110ae6`, predecessor design SHA-256: `28130a16bb970ffb60759bac269e399037cfc04ae080b33adefa5d11ae0e77e6`. The current owner contract describes: Change one named assumption, pin baseline and all other inputs and record exact delta.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 7 of 7 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `sensitivity_analysis.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `analyze` (L73), `list_analyses` (L163).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
sensitivity_analysis flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`sensitivity_analysis.rs.md`](sensitivity_analysis/sensitivity_analysis.rs.md) (SHA-256 `77bcf718a82552598654e5751cb28fd5e64f59c03924b783bae276e443d4df30`).
- [`sensitivity_request.rs.md`](sensitivity_analysis/sensitivity_request.rs.md) (SHA-256 `68a763ecda398819b481e4391ab0e862534f4db1a54ad38faff3b4ac0c7b4310`).
- [`sensitivity_target.rs.md`](sensitivity_analysis/sensitivity_target.rs.md) (SHA-256 `7d2e9cd78b759741ff48c10d199822da7e6acefe2d15fef933281c3341000889`).
- [`sensitivity_variable.rs.md`](sensitivity_analysis/sensitivity_variable.rs.md) (SHA-256 `7d65cbf29e14f03ee68db2d51a608fbaa00d66e38b8265924a9ec3e518e82240`).
- [`sensitivity_baseline.rs.md`](sensitivity_analysis/sensitivity_baseline.rs.md) (SHA-256 `d63e0aa062c9f96e8e786a987c846113aac47009fd87e64c0120f29dd8925fd9`).
- [`sensitivity_range.rs.md`](sensitivity_analysis/sensitivity_range.rs.md) (SHA-256 `d5e9caa6b83be3ab9b0bc6ab9ce99881a45914cb94b0b703b3ef4414a3983940`).
- [`sensitivity_step.rs.md`](sensitivity_analysis/sensitivity_step.rs.md) (SHA-256 `ecd466172e8d2f81049281f94f97541785e52e5015c89c4e7adc6820f1922e7b`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4798 (NotRun).** Compare the pinned `analyze` declaration at source line 73 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `every_variable_is_swept_across_every_step`, `a_revenue_step_moves_a_profit_target_by_six_tenths`, `a_cost_step_moves_a_profit_target_the_other_way`, `a_step_that_leaves_the_target_where_it_was_has_no_elasticity`, `the_most_sensitive_variable_is_the_one_that_moves_the_target_most_on_average`, `the_sweep_needs_a_target_and_a_base_to_measure_against`, `the_listing_is_by_company` No source migration, build, or runtime acceptance was performed.
