<!-- Lookup benchmark correctness gate in Financial Instruments; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for lookup. The planned target `benches/lookup.rs` is declared in its pinned owner design, line 1026.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Measure stable scoped index and rejected unknown/ambiguous query separately. Two instrument IDs share an exchange display symbol. An exact instrument ID resolves one record; unqualified symbol returns ambiguity instead of selecting the first result. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Lookup benchmark correctness gate in Financial Instruments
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

**Proposed; NotRun.** Two instrument IDs share an exchange display symbol. An exact instrument ID resolves one record; unqualified symbol returns ambiguity instead of selecting the first result.
