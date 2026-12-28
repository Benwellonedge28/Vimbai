# Defined benefit calculator

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to [group_accounting/src/pension.rs](../../group_accounting/src/pension.rs.md), which had the same sum in exact decimals. The addresses are the same.

Pinned source: [rust/crates/calculations/equity_payroll/src/pension.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/pension.rs). Git blob `d99b7688bab9e2c05915d2a379135a92c65023b0`.

**Observed at the pin.** calculate_pension rolls obligation/assets, funded position and interest/remeasurement; actual return zero substitutes expected.

**Implementation and preservation contract.** Keep zero fallback but verified zero and missing are not interchangeable in an authoritative path.

**Acceptance and floor.** Zero vs known nonzero return, surplus and deficit, net expense excludes remeasurement.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Separate model results from payroll cash application

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d99b7688bab9e2c05915d2a379135a92c65023b0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Pure pension estimate owner

**Typed input and preconditions:** PlanId, model revision, actuarial cut, exact input facts and contribution receipt reference; pinned returns modeled expense/funded position..

**Required result:** Record reproducible scenario basis; actual contribution requires independent scoped observation and application.

**Failure/no-effect boundary:** No financial instruction, legal applicability or settlement determination from scenario output.

**Acceptance cases (NotRun):**

- B115-14-A: Approved synthetic opening data plus movements reproduce expected model cut.
- B115-14-B: Superseding input creates new model revision while earlier outcome stays static.


## Calculate pension compatibility boundary

### Ownership

This file owns calculate pension existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 43.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate pension behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate pension compatibility boundary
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

**Proposed; NotRun.** Retain original calculate pension scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.
