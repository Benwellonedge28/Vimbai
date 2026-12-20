<!-- Historical resolution benchmark correctness gate in Economic Events; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for historical resolution. The planned target `benches/historical_resolution.rs` is declared in its pinned owner design, line 1179.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Verify effective and recorded temporal outputs under retained editions. Revision B corrects revision A’s occurrence date with a later recorded time. Earlier as-of remains A; querying after the recorded correction yields B and retains A’s reference. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Historical resolution benchmark correctness gate in Economic Events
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

**Proposed; NotRun.** Revision B corrects revision A’s occurrence date with a later recorded time. Earlier as-of remains A; querying after the recorded correction yields B and retains A’s reference.
