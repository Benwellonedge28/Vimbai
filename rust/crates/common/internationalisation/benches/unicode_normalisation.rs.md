<!-- Unicode normalisation benchmark correctness gate in Internationalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for unicode normalisation. The planned target `benches/unicode_normalisation.rs` is declared in its pinned owner design, line 2309.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Measure the named profile or operation with pinned input, explicit budgets and repeatable isolated readers; no unreported truncation or mutation. When a pinned normal-form policy compares 'é' with e + combining acute, normalized display comparison can match; the fixture retains distinct original bytes and IDs for provenance. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Unicode normalisation benchmark correctness gate in Internationalisation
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

**Proposed; NotRun.** When a pinned normal-form policy compares 'é' with e + combining acute, normalized display comparison can match; the fixture retains distinct original bytes and IDs for provenance.
