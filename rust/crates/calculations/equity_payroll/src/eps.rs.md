# Basic continuing and diluted EPS

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to [ratios_statements/src/investor_metrics.rs](../../ratios_statements/src/investor_metrics.rs.md), which had the same sum in exact decimals and answers at `eps`.

Pinned source: [rust/crates/calculations/equity_payroll/src/eps.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/eps.rs). Git blob `d40d54944e4f6ea925314de2bfb7200ace584aa7`.

**Observed at the pin.** calculate_eps verifies denominators and models dilution through treasury-stock method; continuing profit excludes discontinued operations.

**Implementation and preservation contract.** Preserve truncation and anti-dilution floors; do not imply assurance or issue shares.

**Acceptance and floor.** Zero shares, out-of-money options, truncation and continuing versus total profit.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Calculate eps compatibility boundary

### Ownership

This file owns calculate eps existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 36.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate eps behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate eps compatibility boundary
   ↓
Compatibility reader and independent outcome check
~~~

### Scalability

Page bounded fixture data without inventing a semantic domain cap.

### Determinism

Freeze request scope and edition; preserve source ordering during comparisons.

### Resource safety

Use local fixtures and bounded work, with zero external effects.

### Errors

Keep unsupported scope, missing evidence, incomplete coverage and refused input distinct.

### Serialization

Retain pinned response shape and preserve numeric and identity provenance separately.

### Testing

**Proposed; NotRun.** Retain original calculate eps scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.
