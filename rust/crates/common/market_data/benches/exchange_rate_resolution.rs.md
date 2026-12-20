<!-- Exchange rate resolution benchmark correctness gate in Market Data; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for exchange rate resolution. The planned target `benches/exchange_rate_resolution.rs` is declared in its pinned owner design, line 1183.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Resolve synthetic USD/EUR 0.8 from a fresh approved cut. Stale or unknown cut cannot fall back to parity, and inverse only qualifies under declared transformation policy. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Exchange rate resolution benchmark correctness gate in Market Data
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

**Proposed; NotRun.** Resolve synthetic USD/EUR 0.8 from a fresh approved cut. Stale or unknown cut cannot fall back to parity, and inverse only qualifies under declared transformation policy.
