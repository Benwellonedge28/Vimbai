<!-- Covariance matrix benchmark correctness gate in Statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for covariance matrix. The planned target `benches/covariance_matrix.rs` is declared in its pinned owner design, line 1673.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Verify shape and qualified numeric parity before scaling. Use columns x=[1,2,3], y=[2,4,6] and declared population estimator; expect the matrix [[2/3,4/3],[4/3,8/3]] in x,y order within declared numeric tolerance before timing. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Covariance matrix benchmark correctness gate in Statistics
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

**Proposed; NotRun.** Use columns x=[1,2,3], y=[2,4,6] and declared population estimator; expect the matrix [[2/3,4/3],[4/3,8/3]] in x,y order within declared numeric tolerance before timing.
