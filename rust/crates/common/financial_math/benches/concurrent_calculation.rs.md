<!-- Concurrent calculation benchmark correctness gate in Financial Math; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for concurrent calculation. The planned target `benches/concurrent_calculation.rs` is declared in its pinned owner design, line 1079.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Compare independent native concurrent and serial output/evidence deterministically. Evaluate two independent inputs, 50 at zero rate and 100 at 10% for two periods; serial and concurrent runs produce 50 and 121 against matching stable IDs despite swapped completions. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Concurrent calculation benchmark correctness gate in Financial Math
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

**Proposed; NotRun.** Evaluate two independent inputs, 50 at zero rate and 100 at 10% for two periods; serial and concurrent runs produce 50 and 121 against matching stable IDs despite swapped completions.
