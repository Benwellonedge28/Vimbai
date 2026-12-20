<!-- Forecasting benchmark correctness gate in Statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for forecasting. The planned target `benches/forecasting.rs` is declared in its pinned owner design, line 1676.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Verify known vintage and no leakage before timing. In an as-of fixture train on [10,11,12] at cut t=3, then amend held-out t=4 from 13 to 130. The frozen forecast at cut t=3 is unchanged although scoring may differ. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Forecasting benchmark correctness gate in Statistics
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

**Proposed; NotRun.** In an as-of fixture train on [10,11,12] at cut t=3, then amend held-out t=4 from 13 to 130. The frozen forecast at cut t=3 is unchanged although scoring may differ.
