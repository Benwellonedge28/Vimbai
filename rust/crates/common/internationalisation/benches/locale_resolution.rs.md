<!-- Locale resolution benchmark correctness gate in Internationalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for locale resolution. The planned target `benches/locale_resolution.rs` is declared in its pinned owner design, line 2307.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Measure the named profile or operation with pinned input, explicit budgets and repeatable isolated readers; no unreported truncation or mutation. From separate primary and fallback locale descriptors use requested region only when the pinned profile contains it; missing region yields explicit fallback metadata and not an inferred default from user ID. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Locale resolution benchmark correctness gate in Internationalisation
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

**Proposed; NotRun.** From separate primary and fallback locale descriptors use requested region only when the pinned profile contains it; missing region yields explicit fallback metadata and not an inferred default from user ID.
