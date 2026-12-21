<!-- Concurrent readers benchmark correctness gate in Financial Instruments; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for concurrent readers. The planned target `benches/concurrent_readers.rs` is declared in its pinned owner design, line 1031.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Verify pinned vintage remains stable during authorized atomic update. Synthetic note edition 1 has maturity June 1, edition 2 supersedes it with July 1. During activation, a reader pinned to the original edition still sees June 1. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Concurrent readers benchmark correctness gate in Financial Instruments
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

**Proposed; NotRun.** Synthetic note edition 1 has maturity June 1, edition 2 supersedes it with July 1. During activation, a reader pinned to the original edition still sees June 1.
