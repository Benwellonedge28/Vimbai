<!-- Crosswalk lookup benchmark correctness gate in Classification; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for crosswalk lookup. The planned target `benches/crosswalk_lookup.rs` is declared in its pinned owner design, line 1029.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

A one-to-many crosswalk with explicit 60/40 mappings from A retains both destinations and exact proportions; another edition’s 50/50 mapping cannot fill a missing declared edition. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Crosswalk lookup benchmark correctness gate in Classification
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

**Proposed; NotRun.** A one-to-many crosswalk with explicit 60/40 mappings from A retains both destinations and exact proportions; another edition’s 50/50 mapping cannot fill a missing declared edition.
