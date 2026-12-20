<!-- Contractual validation benchmark correctness gate in Financial Instruments; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for contractual validation. The planned target `benches/contractual_validation.rs` is declared in its pinned owner design, line 1029.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Vary leg count and term kinds with known checked outcomes. Approve a fixture schedule with two independent, uniquely identified legs and declared currencies. Duplicating a leg ID with a changed amount fails validation without producing a hypothetical payment. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Contractual validation benchmark correctness gate in Financial Instruments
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

**Proposed; NotRun.** Approve a fixture schedule with two independent, uniquely identified legs and declared currencies. Duplicating a leg ID with a changed amount fails validation without producing a hypothetical payment.
