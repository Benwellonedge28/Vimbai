<!-- Proportional allocation benchmark correctness gate in Financial Math; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for proportional allocation. The planned target `benches/proportional_allocation.rs` is declared in its pinned owner design, line 1076.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Require per-line determinism and residual conservation at scale. Allocate USD 0.05 to three equal claims under declared cent residual ordering. Expected 0.02, 0.02, 0.01 by stable IDs, unchanged by reversing input order, and total 0.05. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Proportional allocation benchmark correctness gate in Financial Math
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

**Proposed; NotRun.** Allocate USD 0.05 to three equal claims under declared cent residual ordering. Expected 0.02, 0.02, 0.01 by stable IDs, unchanged by reversing input order, and total 0.05.
