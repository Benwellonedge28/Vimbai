# benchmarking.rs design contract

**Contract:** TRUST9-036 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/analytics/src/benchmarking.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind benchmark metric, comparison group, source coverage and exact time cut under qualified scope.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BenchmarkCoverageIncomplete prevents certified comparison. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-036-A1

A missing peer's denominator prevents aggregate rank and preserves original observations. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Comparable benchmark index versus percentile evidence

### Ownership

This file owns dimension-compatible comparison to a verified peer median and proof of percentile availability.

### Does not own

This file does not own producing peer source data or interpreting missing cohorts as results.

### Invariants

Legacy place interpolates a quartile label and number from anchors. Qualified view distinguishes ratio index, percentage above median and percentile measured against an eligible distribution. Without a complete approved peer population retain unavailable percentile; a lower-is-better policy changes comparison direction but does not rewrite measured cohort or median.

### Integration

~~~text
Scoped metric, comparable peer cut and approved direction policy
   ↓
Comparable benchmark index versus percentile evidence
   ↓
Analytics benchmarking reports
~~~

### Scalability

Page fixed peer cohort without taking a mean of rounded percentiles.

### Determinism

Pin metric unit, peer eligibility and as-of cut, rule revision and declared ranking direction.

### Resource safety

Check unit/currency compatibility and denominator; prevent unauthorized individual peer disclosure.

### Errors

PeerCoverageIncomplete, MedianZero, PercentileUnavailable.

### Serialization

Metric/run/peer-cut IDs, exact amounts, index and difference with independent optional percentile.

### Testing

**Proposed; NotRun.** USD 150,000 against verified median USD 100,000 yields index 150 and 50% above. Missing cohort distribution makes percentile unavailable; direction policy changes interpretation only.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/analytics/src/benchmarking/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `benchmark.rs.md`, `benchmark_comparability.rs.md`, `benchmark_definition.rs.md`, `benchmark_distribution.rs.md`, `benchmark_methodology.rs.md`, `benchmark_period.rs.md`, `benchmark_registry.rs.md`, `benchmark_source.rs.md`, `benchmark_version.rs.md`, `legacy/mod.rs.md`, `peers/mod.rs.md`, `ranking/mod.rs.md`, `results/mod.rs.md`, `scoring/mod.rs.md`. Enumerate the 14 planned benchmark interfaces, keeping comparison metadata separate from statistical results; metric unit and eligible period must match. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the benchmarking module surface contract for Analytics `benchmarking`. Planned target `src/benchmarking/mod.rs` appears in the [pinned master](../ANALYTICS-DESIGN.md) at source line 1081.

### Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

### Invariants

Separate index from percentile. Comparability requires metric definition, eligible period, scope and unit; direction is explicit. A median alone cannot establish a statistical percentile. Validate quartile ordering and delegate math to Statistics. Expose these mapped children: `benchmark.rs`, `benchmark_comparability.rs`, `benchmark_definition.rs`, `benchmark_distribution.rs`, `benchmark_methodology.rs`, `benchmark_period.rs`, `benchmark_registry.rs`, `benchmark_source.rs`, `benchmark_version.rs`, `legacy/`, `peers/`, `ranking/`, `results/`, `scoring/`. Module import does not execute work. Keep the [existing flat root](benchmarking.rs) as the only Rust module root until a compatibility-tested atomic move. The existing public module exports and payloads must remain available.

### Integration

```text
comparable benchmark and authorized peer evidence
   ↓
benchmarking module surface
   ↓
versioned benchmark review
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

### Scalability

No semantic limit is imposed on eligible benchmarking module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

### Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

### Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

### Errors

Return `BenchmarkIncompatible`, `InsufficientDistribution`, `UndefinedBaseline`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

### Serialization

Version `MetricId`, `Edition`, `PopulationRef`, `Period`, `Unit`, `Direction`, `Index`, `PercentileStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

### Testing

Apply [D](../ANALYTICS-ACCEPTANCE-151.md#d) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.


### File-specific proposed acceptance (NotRun)

Toy benchmark X reports median 10 for period 1 while source observation 10 is period 2; keep comparability unqualified even though values match. Existing flat public imports remain active.

Original acceptance trace: `rust/crates/domains/analytics/ANALYTICS-ACCEPTANCE-151.md#d`.
