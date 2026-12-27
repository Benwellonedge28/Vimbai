# rust/crates/common/calendar/benches/recurrence_expansion.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No part of this crate has been slow in use, so nothing is measured yet. The first one to measure is the list of all time zones, which works out about 600 zones for one answer.

<!-- Recurrence expansion benchmark correctness gate in Calendar; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for recurrence expansion. The planned target `benches/recurrence_expansion.rs` is declared in its pinned owner design, line 1072.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Compare paged expansion to bounded reference and retain occasional exclusions. A daily series on Jan 1–5 excludes Jan 3; one-shot and two-item paged expansion both return days 1, 2, 4, 5 exactly once across cursor renewal. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Recurrence expansion benchmark correctness gate in Calendar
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

**Proposed; NotRun.** A daily series on Jan 1–5 excludes Jan 3; one-shot and two-item paged expansion both return days 1, 2, 4, 5 exactly once across cursor renewal.
