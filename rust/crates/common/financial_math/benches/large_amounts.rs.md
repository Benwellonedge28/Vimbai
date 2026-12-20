<!-- Large amounts benchmark correctness gate in Financial Math; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for large amounts. The planned target `benches/large_amounts.rs` is declared in its pinned owner design, line 1077.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Exercise representability limits explicitly without a semantic maximum. Where working precision permits, adding 0.000001 to 123456789012345678901.550001 produces 123456789012345678901.550002. Lower configured precision returns a capacity or precision result, not silently rounded success. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Large amounts benchmark correctness gate in Financial Math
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

**Proposed; NotRun.** Where working precision permits, adding 0.000001 to 123456789012345678901.550001 produces 123456789012345678901.550002. Lower configured precision returns a capacity or precision result, not silently rounded success.
