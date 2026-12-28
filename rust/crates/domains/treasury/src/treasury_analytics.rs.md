# treasury_analytics.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Works out the first figures of a treasurer with `treasury_fx::analytics`, stores them, and reads the newest back. A figure that could not be worked out is
stored and answered as null. `investment_income` can be sent; without it there is no yield.

Tested in `apps/api-server/tests/treasury_analytics_http.rs`.

**Contract:** TRUST9-106 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/treasury_analytics.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use qualified metric and permitted source cut; distinguish measured, modeled and unavailable values.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryAnalyticsCoverageGap prevents completeness claim. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-106-A1

Missing scheduled liabilities cannot produce certified runway. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Treasury analytics

### Ownership

This file owns Treasury analytics evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Reconcile qualified source coverage, original currency roles and model cut. Incomplete coverage and zero measured result cannot share a KPI status.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Treasury analytics
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

### Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

### Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

### Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

### Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

### Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

### Testing

**Proposed; NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity. Additional module case: Replay unchanged kpi response at original scoped cut and compare strengthened qualification independently. Remove one coverage source and report incomplete status rather than qualified zero. Expected: Reconcile qualified source coverage, original currency roles and model cut. Incomplete coverage and zero measured result cannot share a KPI status.


## Candidate 116: future owner-local module boundary (design-only; NotRun)

The live flat source `src/treasury_analytics.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 778; direct owner-local child documentation verified: analytics_request.rs, analytics_snapshot.rs, cash_efficiency.rs, liquidity_metrics.rs, funding_metrics.rs, debt_metrics.rs, currency_metrics.rs, working_capital_metrics.rs, treasury_performance.rs, trend_analysis_inputs.rs, historical_comparison.rs, analytics_reconciliation.rs. The migration is blocked until source, consumers and acceptance pass independently.

Keep snapshot period, input currency, reporting basis and observed versus forecast values distinct; historical aggregates must not overwrite original observations.

Proposed acceptance (NotRun): Two datasets have equal available USD 100 but one is forecast in year Y+1 and one is observed in year Y; preserve both with distinct evidence and status.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#p` (NotRun).

### Ownership

This file owns the treasury analytics module surface contract for Treasury `treasury_analytics`. The planned target `src/treasury_analytics/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 778.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Keep measured balances, scenario projections and exposure signals distinct. Preserve period/cutoff and delegate reusable math. An alert or crisis plan is inert; no automatic remittance, sanctions decision, risky proposal execution or change of authority. Expose declared child interfaces: `analytics_reconciliation.rs`, `analytics_request.rs`, `analytics_snapshot.rs`, `cash_efficiency.rs`, `currency_metrics.rs`, `debt_metrics.rs`, `funding_metrics.rs`, `historical_comparison.rs`, `liquidity_metrics.rs`, `treasury_performance.rs`, `trend_analysis_inputs.rs`, `working_capital_metrics.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](treasury_analytics.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved assumptions and qualified historical cash facts
   ↓
treasury analytics module surface
   ↓
Treasury forecasting and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible treasury analytics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `MethodUnavailable`, `AssumptionMissing`, `UnverifiedObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ScenarioId`, `SnapshotId`, `AssumptionEdition`, `AsOf`, `Currency`, `UncertaintyRef`, `ExposureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P](../TREASURY-ACCEPTANCE-157.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
