<!-- Registry loading benchmark correctness gate in Currency; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for registry loading. The planned target `benches/registry_loading.rs` is declared in its pinned owner design, line 671.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Verify semantic identity and numeric kind as well as syntax. A new currency edition carries conflicting records under one stable code; loader rejects activation as a whole and preserves the prior reader snapshot. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Registry loading benchmark correctness gate in Currency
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

**Proposed; NotRun.** A new currency edition carries conflicting records under one stable code; loader rejects activation as a whole and preserves the prior reader snapshot.
