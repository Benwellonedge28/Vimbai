<!-- Stream replay benchmark correctness gate in Market Data; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for stream replay. The planned target `benches/stream_replay.rs` is declared in its pinned owner design, line 1188.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Feed source positions 4, 5, 5 duplicate and 6 through resumable replay. Unique ordered run emits 4,5,6 once and checkpoints 6 only after qualified processing of positions 5 and 6. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Stream replay benchmark correctness gate in Market Data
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

**Proposed; NotRun.** Feed source positions 4, 5, 5 duplicate and 6 through resumable replay. Unique ordered run emits 4,5,6 once and checkpoints 6 only after qualified processing of positions 5 and 6.
