# investment_monitoring.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Investment portfolios.

| Rule | Where it is tested |
| --- | --- |
| A quantity or price that cannot be read is an error, for the holding and for the totals | Not tested in this file; `amount_on` itself is tested in the database part |

**Contract:** TRUST9-052 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/investment_monitoring.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind observed holding/exposure and valuation cut, preserving incomplete or stale coverage; no trade dispatch.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvestmentValuationIncomplete prevents total qualification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-052-A1

One stale price among three positions makes complete valuation unavailable. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Measured portfolio performance versus placeholders

### Ownership

This file owns dated return provenance and completeness for observed portfolio data.

### Does not own

This file does not own orders, investment custody or authoritative market observations.

### Invariants

Legacy metrics use zero placeholders for daily/cumulative return. A qualified series must have compatible opening/closing cuts and dated owner flows on the chosen return basis; unknown or unsupported denominator yields no rate. Do not use unrealized gain percentage as daily or cumulative return.

### Integration

~~~text
Holding snapshots and dated external flows
   ↓
Measured portfolio performance versus placeholders
   ↓
Authorized portfolio reporting
~~~

### Scalability

Support paged time series with per-period coverage and explicit gaps.

### Determinism

Pin cuts, return convention, flow sequence and rate evidence revisions.

### Resource safety

Use withdrawn-scope filtering before rendering data and keep exact decimals until approved output precision.

### Errors

ReturnNotEvaluated, IncompleteSeries, UndefinedBasis.

### Serialization

Portfolio and series IDs, dates, method/revision, exact rates only when qualified and coverage.

### Testing

**Proposed; NotRun.** Placeholder zero without paired cuts yields NotEvaluated; a verified unchanged no-flow interval can show genuine 0%; a unit flow not captured leaves the series incomplete.
