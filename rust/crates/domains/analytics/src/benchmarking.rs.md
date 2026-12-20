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
