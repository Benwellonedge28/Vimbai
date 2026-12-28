# rust/crates/common/calendar/benches/date_conversion.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No part of this crate has been slow in use, so nothing is measured yet. The first one to measure is the list of all time zones, which works out about 600 zones for one answer.

<!-- Date conversion benchmark correctness gate in Calendar; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for date conversion. The planned target `benches/date_conversion.rs` is declared in its pinned owner design, line 1066.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Benchmark valid inverse conversions and explicit out-of-range separately. In a Gregorian profile, 2024-02-29 maps to day offset 59 from 2024-01-01 and round-trips; 2023-02-29 is rejected rather than normalized to March. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Date conversion benchmark correctness gate in Calendar
   ↓
Benchmark correctness and capacity readers
~~~

# Scalability

Vary fixture size and working-set budget separately; a measured throughput is not a supported cardinality ceiling.

# Determinism

Keep fixture editions, reference answers and scope stable; rerun correctness separately from timing and record any warm/cold differences.

# Resource safety

Keep fixtures local, inert and bounded; use safe Rust. Release benchmark allocations after each sample and do not access business records.

# Errors

Report ReferenceMismatch, UnsupportedFixture, IncompleteCoverage or BudgetExceeded separately; omit timings when correctness fails.

# Serialization

Retain fixture ID, edition and method, workload size, observed/error qualifier, timing basis and separate correctness verdict.

# Testing

**Proposed; NotRun.** In a Gregorian profile, 2024-02-29 maps to day offset 59 from 2024-01-01 and round-trips; 2023-02-29 is rejected rather than normalized to March.
