# rolling_forecast.rs design contract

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
