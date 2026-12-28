# rust/crates/common/units/benches/quantity_arithmetic.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No measurement was made that shows units to be slow.

<!-- Quantity arithmetic benchmark correctness gate in Units; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for quantity arithmetic. The planned target `benches/quantity_arithmetic.rs` is declared in its pinned owner design, line 1062.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

For compatible 1500 m and 1.25 km inputs, require 2750 m after pinned conversion; substituting 1.25 seconds returns IncompatibleDimension and does not return 1501.25 m. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Quantity arithmetic benchmark correctness gate in Units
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

**Proposed; NotRun.** For compatible 1500 m and 1.25 km inputs, require 2750 m after pinned conversion; substituting 1.25 seconds returns IncompatibleDimension and does not return 1501.25 m.
