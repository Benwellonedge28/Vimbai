<!-- Cost query performance evidence profile; planned design only, no implementation claimed. -->

# Ownership

This file owns run budget and reproducible instrumentation settings.

# Does not own

This file does not own claiming acceptance from throughput or writing accounting.

# Invariants

Cold and warm runs use same exact expected output and stable scope; cancellation never certifies completeness.

# Integration

~~~text
Release qualification and execution profile
   ↓
Cost query performance evidence profile
   ↓
Cost query test and telemetry
~~~

# Scalability

Measure bounded rows, bytes and elapsed separately by fixture.

# Determinism

Pin dataset, plan and ordering across runs.

# Resource safety

Do not skip dense scope when budget exceeded; emit explicit status.

# Errors

BudgetExhausted, CancelledIncomplete.

# Serialization

Encode measurement environment and evidence status separately.

# Testing

**Proposed; NotRun.** Cold/warm sparse and dense fixture with stable input and exact count; cancelled output is not complete.
