<!-- Optimisation benchmark correctness gate in Statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for optimisation. The planned target `benches/optimisation.rs` is declared in its pinned owner design, line 1682.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Benchmark approved local statistical fitting objectives only. Fit mean location for synthetic measurements [1,3,5] by squared residual with approved bounds [0,6]; optimum is 3 with objective 8. Require reported convergence diagnostics, not just a finite candidate. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Optimisation benchmark correctness gate in Statistics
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

**Proposed; NotRun.** Fit mean location for synthetic measurements [1,3,5] by squared residual with approved bounds [0,6]; optimum is 3 with objective 8. Require reported convergence diagnostics, not just a finite candidate.
