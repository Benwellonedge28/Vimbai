<!-- Distributed merge benchmark correctness gate in Statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for distributed merge. The planned target `benches/distributed_merge.rs` is declared in its pinned owner design, line 1685.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Vary disjoint partitions and reject duplicate IDs. Merge disjoint partitions A=[0,2] and B=[4,6]; count 4, mean 3. Replaying A with a changed value is conflicting provenance and cannot be counted as another partition. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Distributed merge benchmark correctness gate in Statistics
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

**Proposed; NotRun.** Merge disjoint partitions A=[0,2] and B=[4,6]; count 4, mean 3. Replaying A with a changed value is conflicting provenance and cannot be counted as another partition.
