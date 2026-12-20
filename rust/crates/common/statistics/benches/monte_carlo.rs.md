<!-- Monte carlo benchmark correctness gate in Statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for monte carlo. The planned target `benches/monte_carlo.rs` is declared in its pinned owner design, line 1678.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Run reproducible benign seeded simulation and verify confidence qualifiers. Replay a benign seeded inventory-demand simulation with identical method and fixture order; its reported estimate and declared interval qualifiers are repeatable. Missing a seed is explicit, not treated as equivalent evidence. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Monte carlo benchmark correctness gate in Statistics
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

**Proposed; NotRun.** Replay a benign seeded inventory-demand simulation with identical method and fixture order; its reported estimate and declared interval qualifiers are repeatable. Missing a seed is explicit, not treated as equivalent evidence.
