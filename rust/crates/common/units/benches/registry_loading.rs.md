# rust/crates/common/units/benches/registry_loading.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No measurement was made that shows units to be slow.

<!-- Registry loading benchmark correctness gate in Units; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for registry loading. The planned target `benches/registry_loading.rs` is declared in its pinned owner design, line 1066.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

With edition 3 loaded, submit edition 4 containing identical unit IDs and different dimensional definitions; reject activation and ensure a subsequent lookup still returns edition 3. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Registry loading benchmark correctness gate in Units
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

**Proposed; NotRun.** With edition 3 loaded, submit edition 4 containing identical unit IDs and different dimensional definitions; reject activation and ensure a subsequent lookup still returns edition 3.
