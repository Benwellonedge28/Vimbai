<!-- Classification search benchmark correctness gate in Commodities; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for classification search. The planned target `benches/classification_search.rs` is declared in its pinned owner design, line 1211.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Historical copies preserve original units, descriptor identities and approved data. A grain descriptor moves from group G1 to G2 in edition 2. Search on the edition-1 group still returns the original ID and report dates after the new effective cut use G2 only. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Classification search benchmark correctness gate in Commodities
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

**Proposed; NotRun.** A grain descriptor moves from group G1 to G2 in edition 2. Search on the edition-1 group still returns the original ID and report dates after the new effective cut use G2 only.
