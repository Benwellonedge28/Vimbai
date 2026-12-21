<!-- Batch calculation benchmark correctness gate in Financial Math; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for batch calculation. The planned target `benches/batch_calculation.rs` is declared in its pinned owner design, line 1078.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Verify all statuses and distinct inputs retained under load. Three requests include valid zero-rate value, invalid domain, and stale rate revision. Preserve all three IDs and statuses; neither failing slot disappears nor becomes a numerical zero. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Batch calculation benchmark correctness gate in Financial Math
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

**Proposed; NotRun.** Three requests include valid zero-rate value, invalid domain, and stale rate revision. Preserve all three IDs and statuses; neither failing slot disappears nor becomes a numerical zero.
