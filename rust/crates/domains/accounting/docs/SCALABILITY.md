# Scalability

## Normative responsibility

Support local, offline and distributed workloads with bounded resource use.

## Integration and behavior

Use pagination, streaming, backpressure and policy-driven budgets; delegate scheduling and concurrency infrastructure.

## Acceptance criteria

Test large datasets, concurrent requests and explicit resource exhaustion.

## Implementation status

Proposed design; repository-wide interface verification and implementation remain pending.

## Controlling reconciliation — revision 106

Proposed allocation: `execution/ports.rs; api/queries.rs` (existing proposed modules; no new infrastructure engine).

Accept explicit resource budget and snapshot-bound continuation. Stable ordering includes unique tie-breaker; incomplete results carry scope and continuation. No fixed record ceilings or silent truncation. Runtime owns scheduling and backpressure.

Acceptance: A report exceeding budget returns incomplete with continuation; resumed pages equal complete snapshot without duplicate rows.
