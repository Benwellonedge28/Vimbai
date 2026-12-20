<!-- Streaming validation benchmark correctness gate in Economic Events; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for streaming validation. The planned target `benches/streaming_validation.rs` is declared in its pinned owner design, line 1180.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Ensure chunked validation equal reference and measure completeness/resource policy. Validate three pages of synthetic records where the middle has one malformed row. Report all input positions and the error; do not count a truncated successful prefix as complete. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Streaming validation benchmark correctness gate in Economic Events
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

**Proposed; NotRun.** Validate three pages of synthetic records where the middle has one malformed row. Report all input positions and the error; do not count a truncated successful prefix as complete.
