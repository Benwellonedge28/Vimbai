<!-- Approximate statistics benchmark correctness gate in Statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for approximate statistics. The planned target `benches/approximate_statistics.rs` is declared in its pinned owner design, line 1684.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Check declared bounds versus exact qualified fixture before timings. Synthetic 0–1000 integral observations have exact reference mean 500. A result 504 is inside claimed absolute error ±5; 506 violates the same bound and is not publishable as qualified timing. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Approximate statistics benchmark correctness gate in Statistics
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

**Proposed; NotRun.** Synthetic 0–1000 integral observations have exact reference mean 500. A result 504 is inside claimed absolute error ±5; 506 violates the same bound and is not publishable as qualified timing.
