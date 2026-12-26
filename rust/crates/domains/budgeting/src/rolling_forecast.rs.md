# rolling_forecast.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The rolling forecast.

| Rule | Where it is tested |
| --- | --- |
| A forecast value that cannot be read stops the comparison with the actual value | Not tested in this file; `amount_on` itself is tested in the database part |

**Contract:** TRUST7-066 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/rolling_forecast.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind assumptions, horizon and verified actual cut; snapshot new estimate without rewriting actuals.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ForecastCutIncomplete prevents qualified output. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-066-A1

Missing month distinguished from known zero month. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Forecast actual coverage and undefined ratios

### Ownership

This file owns variance projection and comparison coverage.

### Does not own

This file does not own producing ledger actuals, changing approved budgets, or booking unsupported receipts.

### Invariants

Legacy update_actual accepts caller values and rewrites period fields; keep compatibility while a qualified variance requires independently verified actuals tied to the same dimension and period. Publish absolute variance when comparable. If approved baseline is zero, the relative ratio is undefined, not measured zero. Unverified actuals remain separate from the verified numerator.

### Integration

~~~text
Frozen forecast edition and qualified actual snapshots
   ↓
Forecast actual coverage and undefined ratios
   ↓
Planning and management reporting
~~~

### Scalability

Page comparable dimension rows and disclose incomplete coverage before totals.

### Determinism

Pin amount, direction and denominator policy, period and source cutoff before computing.

### Resource safety

Use exact Money; do not combine currencies or overwrite original forecast periods.

### Errors

ActualUnverified, DimensionMismatch and RelativeVarianceUndefined remain distinct.

### Serialization

Forecast/revision, period and dimension IDs, exact actual/baseline/difference, nullable ratio and reason.

### Testing

**Proposed; NotRun.** USD 0 approved baseline and USD 15 verified actual gives USD 15 absolute variance and undefined relative variance. An additional USD 5 local entry cannot change that verified result.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the rolling forecast module surface contract for Budgeting `rolling_forecast`. The planned target `src/rolling_forecast/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 1824.

The future planned module rust/crates/domains/budgeting/src/rolling_forecast/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 1824.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Expose declared child interfaces: `actual_incorporation.rs`, `forecast_baseline_comparison.rs`, `incremental_forecast_refresh.rs`, `period_append.rs`, `period_expiry.rs`, `remaining_period_projection.rs`, `rolling_forecast.rs`, `rolling_forecast_definition.rs`, `rolling_forecast_evidence.rs`, `rolling_forecast_history.rs`, `rolling_frequency.rs`, `rolling_horizon.rs`, `rolling_period.rs`, `rolling_policy.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](rolling_forecast.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Preserve forecast edition and explicit as-of cut in historical summaries, separating projected records from supplied observed results. Existing flat module remains sole implementation root until reviewed atomic cutover with stable public names and response semantics. Direct child designs (not source): [actual_incorporation.rs.md](rolling_forecast/actual_incorporation.rs.md), [forecast_baseline_comparison.rs.md](rolling_forecast/forecast_baseline_comparison.rs.md), [incremental_forecast_refresh.rs.md](rolling_forecast/incremental_forecast_refresh.rs.md), [period_append.rs.md](rolling_forecast/period_append.rs.md), [period_expiry.rs.md](rolling_forecast/period_expiry.rs.md), [remaining_period_projection.rs.md](rolling_forecast/remaining_period_projection.rs.md), [rolling_forecast.rs.md](rolling_forecast/rolling_forecast.rs.md), [rolling_forecast_definition.rs.md](rolling_forecast/rolling_forecast_definition.rs.md), [rolling_forecast_evidence.rs.md](rolling_forecast/rolling_forecast_evidence.rs.md), [rolling_forecast_history.rs.md](rolling_forecast/rolling_forecast_history.rs.md), [rolling_frequency.rs.md](rolling_forecast/rolling_frequency.rs.md), [rolling_horizon.rs.md](rolling_forecast/rolling_horizon.rs.md), [rolling_period.rs.md](rolling_forecast/rolling_period.rs.md), [rolling_policy.rs.md](rolling_forecast/rolling_policy.rs.md).

# Integration

```text
approved scenario inputs and pure calculation owners
   ↓
rolling forecast module surface
   ↓
budget projections and decision review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible rolling forecast module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Forecast F1 cut C1 remains historical when F2 cut C2 arrives; observed result absent. Verify flat/planned response descriptors preserve F1/C1 and F2/C2 separately and observed result missing, with no budget/ledger effect.


Apply [E](../BUDGETING-ACCEPTANCE-154.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/rolling_forecast.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/rolling_forecast/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:1824`). The current flat module remains the single active implementation. Current source SHA-256: `c503b142024f636e23d2a931cfa0e0b22f978c221163f4c05f23b69a979037b6`, predecessor design SHA-256: `b718aa407f1bb76951ba7502354f222ce256fe791339691447864f8439dead6b`. The current owner contract describes: Bind assumptions, horizon and verified actual cut; snapshot new estimate without rewriting actuals.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 14 of 14 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `rolling_forecast.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create` (L77), `list_forecasts` (L147), `forecast_by_id` (L163), `update_actual` (L181), `roll` (L245).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
rolling_forecast flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`rolling_forecast.rs.md`](rolling_forecast/rolling_forecast.rs.md) (SHA-256 `e425a0b3622041a371a3d40fbf77a74a09c86b97981455ed8c314847541961f7`).
- [`rolling_forecast_definition.rs.md`](rolling_forecast/rolling_forecast_definition.rs.md) (SHA-256 `a88a892f93724dd1ea6f1da4b0708654bda3f4259893d3647d9e83a64df6d447`).
- [`rolling_horizon.rs.md`](rolling_forecast/rolling_horizon.rs.md) (SHA-256 `88f262de48fd19fc48b0c12ad465680288b997e8f086d5a5cfe161ccc14bf386`).
- [`rolling_frequency.rs.md`](rolling_forecast/rolling_frequency.rs.md) (SHA-256 `65c0a45e5303f588fd0c8e4f69f53f5b130cfff744d1f52081a1dc00564e598e`).
- [`rolling_period.rs.md`](rolling_forecast/rolling_period.rs.md) (SHA-256 `6defe368924fe35335e1951f6baa4c053cc69e88e756198abcebcbbd84eec636`).
- [`rolling_policy.rs.md`](rolling_forecast/rolling_policy.rs.md) (SHA-256 `9b0f21f728554e60262726d7fdca66dd2e1c467cba567700b72cbb3636b18ab2`).
- [`period_append.rs.md`](rolling_forecast/period_append.rs.md) (SHA-256 `91c6254db85de89dbdbbdf789bc106a729a1dd5456335b61dc9e5ab136a017c7`).
- [`period_expiry.rs.md`](rolling_forecast/period_expiry.rs.md) (SHA-256 `69171ef03be14e874089cd54d854169e31b07af9f1647c66a9f053274da88f24`).
- [`actual_incorporation.rs.md`](rolling_forecast/actual_incorporation.rs.md) (SHA-256 `6150c66b879e9c2f9496a4a791adb054e1a30f762a5d94a3c063b8f1a0534f03`).
- [`remaining_period_projection.rs.md`](rolling_forecast/remaining_period_projection.rs.md) (SHA-256 `1181c9d61b8cb05ab8c474712da19b65d0f64d48ecaf8a34f707505bd3b8898f`).
- [`incremental_forecast_refresh.rs.md`](rolling_forecast/incremental_forecast_refresh.rs.md) (SHA-256 `5963a8796f7116072dff9870388db8e15ded3b92a0e33ed520e51b7ee0a99991`).
- [`forecast_baseline_comparison.rs.md`](rolling_forecast/forecast_baseline_comparison.rs.md) (SHA-256 `8887ddf442b1b4c361d4cf2b54a0d72fb457bf37c87dbdc1ecbe43ff664f8264`).
- [`rolling_forecast_history.rs.md`](rolling_forecast/rolling_forecast_history.rs.md) (SHA-256 `10437871d28858f49346a78bbb647e057c3df81001ee4255b98309c6d430a3e8`).
- [`rolling_forecast_evidence.rs.md`](rolling_forecast/rolling_forecast_evidence.rs.md) (SHA-256 `a77da9708fd32ff305d0bdd172b8a16b7673d7cc4aee4d9f90e5ac7f77b35840`).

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

**Proposed EXT142-FACADE-4782 (NotRun).** Compare the pinned `create` declaration at source line 77 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_forecast_starts_at_its_first_period`, `a_frequency_the_service_does_not_know_is_refused`, `a_forecast_with_no_periods_falls_back_to_monthly_and_no_current_period`, `recording_an_actual_measures_it_against_the_forecast`, `an_actual_for_a_period_the_forecast_does_not_carry_reports_no_variance`, `rolling_appends_and_reports_how_many_periods_the_forecast_now_holds`, `a_forecast_the_caller_does_not_hold_is_a_miss`, `the_listing_narrows_by_metric` No source migration, build, or runtime acceptance was performed.
