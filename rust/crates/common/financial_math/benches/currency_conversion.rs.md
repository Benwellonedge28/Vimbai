<!-- Currency conversion benchmark correctness gate in Financial Math; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for currency conversion. The planned target `benches/currency_conversion.rs` is declared in its pinned owner design, line 1075.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Measure matched, mismatched and absent rate cases separately. A pinned USD/EUR quote of 0.8 converts USD 10 to EUR 8; same scalar with reversed currency pair is not interchangeable, and missing quote cannot resolve to parity. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Currency conversion benchmark correctness gate in Financial Math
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

**Proposed; NotRun.** A pinned USD/EUR quote of 0.8 converts USD 10 to EUR 8; same scalar with reversed currency pair is not interchangeable, and missing quote cannot resolve to parity.
