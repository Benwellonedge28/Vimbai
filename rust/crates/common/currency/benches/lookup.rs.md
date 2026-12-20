<!-- Lookup benchmark correctness gate in Currency; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for lookup. The planned target `benches/lookup.rs` is declared in its pinned owner design, line 670.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Verify semantic identity and numeric kind as well as syntax. An alphabetic test-code alias assigned to ID A expires before edition 2; edition-1 lookups still resolve A while edition-2 lookups after expiry report expired alias, not an unrelated code. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Lookup benchmark correctness gate in Currency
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

**Proposed; NotRun.** An alphabetic test-code alias assigned to ID A expires before edition 2; edition-1 lookups still resolve A while edition-2 lookups after expiry report expired alias, not an unrelated code.
