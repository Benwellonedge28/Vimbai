<!-- Scope matching benchmark correctness gate in Jurisdiction; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for scope matching. The planned target `benches/scope_matching.rs` is declared in its pinned owner design, line 1212.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Run the named lookup or traversal against a pinned, varied fixture including unknown and competing claims; benchmark results cannot grant legal authority. A record has scopes A and B in separate edition snapshots. A request for scope C returns out-of-scope instead of accepting a lexical prefix match. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Scope matching benchmark correctness gate in Jurisdiction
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

**Proposed; NotRun.** A record has scopes A and B in separate edition snapshots. A request for scope C returns out-of-scope instead of accepting a lexical prefix match.
