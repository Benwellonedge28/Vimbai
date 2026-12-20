<!-- Jurisdiction lookup benchmark correctness gate in Jurisdiction; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for jurisdiction lookup. The planned target `benches/jurisdiction_lookup.rs` is declared in its pinned owner design, line 1208.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Run the named lookup or traversal against a pinned, varied fixture including unknown and competing claims; benchmark results cannot grant legal authority. Two synthetic hierarchy records share short code 'N'. A query supplying parent and edition resolves the correct region; omitting parent cannot select by input order. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Jurisdiction lookup benchmark correctness gate in Jurisdiction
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

**Proposed; NotRun.** Two synthetic hierarchy records share short code 'N'. A query supplying parent and edition resolves the correct region; omitting parent cannot select by input order.
