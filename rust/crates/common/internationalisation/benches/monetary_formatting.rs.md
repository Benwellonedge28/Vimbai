<!-- Monetary formatting benchmark correctness gate in Internationalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for monetary formatting. The planned target `benches/monetary_formatting.rs` is declared in its pinned owner design, line 2313.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Measure the named profile or operation with pinned input, explicit budgets and repeatable isolated readers; no unreported truncation or mutation. For USD 0.05 in a two-decimal rendering profile, round-trip exact 0.05 with USD preserved. A second currency sharing dollar glyph must keep its actual code. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Monetary formatting benchmark correctness gate in Internationalisation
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

**Proposed; NotRun.** For USD 0.05 in a two-decimal rendering profile, round-trip exact 0.05 with USD preserved. A second currency sharing dollar glyph must keep its actual code.
