<!-- Schedule generation benchmark correctness gate in Calendar; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for schedule generation. The planned target `benches/schedule_generation.rs` is declared in its pinned owner design, line 1073.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Compare exact stable sequence and role adjustments across chunks. Unadjusted weekly anchors Jan 5, 12 and 19 stay anchored when Jan 12 rolls to Jan 13 under Following; concatenated one-row pages retain Jan 5, 13, 19. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Schedule generation benchmark correctness gate in Calendar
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

**Proposed; NotRun.** Unadjusted weekly anchors Jan 5, 12 and 19 stay anchored when Jan 12 rolls to Jan 13 under Following; concatenated one-row pages retain Jan 5, 13, 19.
