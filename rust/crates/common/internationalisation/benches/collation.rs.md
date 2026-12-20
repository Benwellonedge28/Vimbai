<!-- Collation benchmark correctness gate in Internationalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for collation. The planned target `benches/collation.rs` is declared in its pinned owner design, line 2311.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Measure the named profile or operation with pinned input, explicit budgets and repeatable isolated readers; no unreported truncation or mutation. Using an explicit fixture with collation order a, ä, z, input [z,ä,a] returns [a,ä,z]; another locale exposing a different order must not change the first locale's cached result. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Collation benchmark correctness gate in Internationalisation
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

**Proposed; NotRun.** Using an explicit fixture with collation order a, ä, z, input [z,ä,a] returns [a,ä,z]; another locale exposing a different order must not change the first locale's cached result.
