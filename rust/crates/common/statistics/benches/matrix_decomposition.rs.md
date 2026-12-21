<!-- Matrix decomposition benchmark correctness gate in Statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for matrix decomposition. The planned target `benches/matrix_decomposition.rs` is declared in its pinned owner design, line 1680.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Use well-characterized real statistical matrices and residual checks. Use the real symmetric covariance [[3,1],[1,3]], with eigenvalues 4 and 2; check reconstruction residual and orthogonality at declared tolerance, allowing opposite signs of equivalent eigenvectors. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Matrix decomposition benchmark correctness gate in Statistics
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

**Proposed; NotRun.** Use the real symmetric covariance [[3,1],[1,3]], with eigenvalues 4 and 2; check reconstruction residual and orthogonality at declared tolerance, allowing opposite signs of equivalent eigenvectors.
