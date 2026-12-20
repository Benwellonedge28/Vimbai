<!-- Mapping resolution benchmark correctness gate in Classification; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for mapping resolution. The planned target `benches/mapping_resolution.rs` is declared in its pinned owner design, line 1028.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

For the same external code, a direct exact match tied with another exact match is Ambiguous; changing source order does not choose an authority. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Mapping resolution benchmark correctness gate in Classification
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

**Proposed; NotRun.** For the same external code, a direct exact match tied with another exact match is Ambiguous; changing source order does not choose an authority.
