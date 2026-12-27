# benchmarking.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A figure is placed in its band exactly, whatever the size of the metric. Until 2026-12-27 a band narrower than one was measured as if it were one | `a_figure_is_placed_in_the_band_it_lands_in` |
| Where the best quarter of the industry has the smaller figure, as with days to collect a debt, less is better | `a_figure_is_placed_in_the_band_it_lands_in` |
| A figure that is missing or cannot be read is refused, and so is a median outside its quartiles. They used to count as zero | `a_figure_that_is_missing_or_cannot_be_read_is_refused` |
| Figures leave as text with at least two places, the percentile with two | `a_book_is_benchmarked_against_a_metric_it_defined` |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/analytics/src/benchmarking.rs` to the master-planned future façade `rust/crates/domains/analytics/src/benchmarking/mod.rs` (master `rust/crates/domains/analytics/ANALYTICS-DESIGN.md:1081`). The current flat module remains the single active implementation. Current source SHA-256: `9f2becaa8b02ffdeeec065b461cbc5e331cab9628bced666c679d21dced9a4af`, predecessor design SHA-256: `da4583d47aef5176bf9ceef3f242458f1da98313a3c4ee791696bc0fda8758ab`. The current owner contract describes: Bind benchmark metric, comparison group, source coverage and exact time cut under qualified scope.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 9 of 9 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `benchmarking.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `METRIC` (L28), `RESULT` (L30), `PEER` (L32), `CATEGORIES` (L35), `place` (L48), `create_metric` (L77), `benchmark_metrics` (L105), `benchmark` (L120), `benchmark_results` (L153), `add_peer_comparison` (L173), `peer_comparisons` (L192), `rating_label` (L209).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
benchmarking flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`benchmark.rs.md`](benchmarking/benchmark.rs.md) (SHA-256 `93d1d533b75d25c5273399892d8b7de14235bc352e2b172c761251ba202a3bed`).
- [`benchmark_definition.rs.md`](benchmarking/benchmark_definition.rs.md) (SHA-256 `49c6e5914bf5bf26ecceee48ba632789bc8d06657a3ed7bff8e6115a411a8464`).
- [`benchmark_registry.rs.md`](benchmarking/benchmark_registry.rs.md) (SHA-256 `612dc00726d7bb3b3167e189d3325744e2677ecd98b002d59bdb8671c67f2bdb`).
- [`benchmark_version.rs.md`](benchmarking/benchmark_version.rs.md) (SHA-256 `c3fa995a08e427505cfd8628fba32ef272927fe207b15e7808d047059e4f4179`).
- [`benchmark_methodology.rs.md`](benchmarking/benchmark_methodology.rs.md) (SHA-256 `b6cc99908fd9b5e69d468fc095a24c76beec3343b5ef77f32ab71e37f1124bb1`).
- [`benchmark_source.rs.md`](benchmarking/benchmark_source.rs.md) (SHA-256 `753427b5951f83e45f789239da510bdc0b3706fe04a89719665a5550d638fe1a`).
- [`benchmark_period.rs.md`](benchmarking/benchmark_period.rs.md) (SHA-256 `62b7f22353b1633af28fe22f9864bb29a5d7fbcbb51cb58e5e4b80cfdab85a0d`).
- [`benchmark_distribution.rs.md`](benchmarking/benchmark_distribution.rs.md) (SHA-256 `6053129a2933f06e4f0f3609e0553b1fdb9366706888e2e15c5836a509e48317`).
- [`benchmark_comparability.rs.md`](benchmarking/benchmark_comparability.rs.md) (SHA-256 `55cd831f1eea9f4ab7c3c639e821275986b157c87a6b6613925cdf4a569864a8`).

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

**Proposed EXT142-FACADE-4362 (NotRun).** Compare the pinned `METRIC` declaration at source line 28 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_figure_is_placed_in_the_band_it_lands_in`, `a_book_is_benchmarked_against_a_metric_it_defined`, `a_peer_figure_survives_the_metric_it_arrived_before` No source migration, build, or runtime acceptance was performed.
