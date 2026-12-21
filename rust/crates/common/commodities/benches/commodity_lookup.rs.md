<!-- Commodity lookup benchmark correctness gate in Commodities; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for commodity lookup. The planned target `benches/commodity_lookup.rs` is declared in its pinned owner design, line 1210.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Historical copies preserve original units, descriptor identities and approved data. Two grades use label 'Standard' on different commodity IDs; require commodity and grade context. A label-only query must not return the currently stocked item by inference. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Commodity lookup benchmark correctness gate in Commodities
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

**Proposed; NotRun.** Two grades use label 'Standard' on different commodity IDs; require commodity and grade context. A label-only query must not return the currently stocked item by inference.
