<!-- Requirement lookup benchmark correctness gate in Standards; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for requirement lookup. The planned target `benches/requirement_lookup.rs` is declared in its pinned owner design, line 1143.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Keep catalogue visibility distinct from reproduction rights and actual package verification. Requirement identifier R2 exists in E1 and E2 with distinct metadata. Return the requested edition’s reference—not restricted contents or a compliance assertion. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Requirement lookup benchmark correctness gate in Standards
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

**Proposed; NotRun.** Requirement identifier R2 exists in E1 and E2 with distinct metadata. Return the requested edition’s reference—not restricted contents or a compliance assertion.
