<!-- Time series benchmark correctness gate in Statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for time series. The planned target `benches/time_series.rs` is declared in its pinned owner design, line 1675.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Check irregular spacing and exact vintage before timing. Observations at t=0,2,5 days remain irregular when passed into the series benchmark; reject a regular-grid-only method unless a versioned resampling policy is explicit. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Time series benchmark correctness gate in Statistics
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

**Proposed; NotRun.** Observations at t=0,2,5 days remain irregular when passed into the series benchmark; reject a regular-grid-only method unless a versioned resampling policy is explicit.
