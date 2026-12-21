<!-- Candle aggregation benchmark correctness gate in Market Data; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for candle aggregation. The planned target `benches/candle_aggregation.rs` is declared in its pinned owner design, line 1187.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Ordered prices 10, 13, 11 in the same fixture window produce O=10,H=13,L=10,C=11. A late correction to 13 creates a new vintage without replacing the first qualified closed-candle view. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Candle aggregation benchmark correctness gate in Market Data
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

**Proposed; NotRun.** Ordered prices 10, 13, 11 in the same fixture window produce O=10,H=13,L=10,C=11. A late correction to 13 creates a new vintage without replacing the first qualified closed-candle view.
