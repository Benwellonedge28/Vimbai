# lib.rs design contract

**Contract:** TRUST9-037 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/analytics/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose permitted derived analytics only, retaining source provenance and no canonical transaction authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AnalyticsInputUnqualified may not be reported verified. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-037-A1

Incomplete report handled without changing underlying Books or ledger records. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Benchmark comparison evidence at the public boundary

### Ownership

This file owns public admission and interpretation of benchmark comparison results.

### Does not own

This file does not own constructing benchmark peer data, recalculating source amounts or assigning percentile without a distribution.

### Invariants

A comparison index and a percentile are independent read claims. Keep the legacy comparison reader compatible, but publish a qualified index only from like-scope comparable metrics; publish a percentile only with an eligible empirical distribution and declared method.

### Integration

~~~text
Scoped metric snapshot and authorized benchmark cohort
   ↓
Benchmark comparison evidence at the public boundary
   ↓
Analytics comparative readers
~~~

### Scalability

Validate eligibility over complete cohort pages without exposing peers to unauthorized readers.

### Determinism

Pin benchmark cohort and metric direction, unit, period and method prior to comparison.

### Resource safety

Do not expose individual peer data through metadata; suppress qualified status when inputs or cohort coverage are incomplete.

### Errors

MetricNotComparable; DistributionUnavailable; CohortCoverageIncomplete.

### Serialization

Keep metric ID/unit/cut, comparison index plus independent percentile outcome, and aggregate cohort evidence reference.

### Testing

**Proposed; NotRun.** USD 150,000 versus median USD 100,000 produces index 150 and 50% above median, not percentile 150. Removing the empirical distribution leaves the qualified index intact and percentile unavailable.

Provenance: pinned owner source, line 11; original design case `rust/crates/domains/analytics/ANALYTICS-ACCEPTANCE-151.md#D`.
