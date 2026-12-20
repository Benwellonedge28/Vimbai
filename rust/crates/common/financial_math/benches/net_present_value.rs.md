<!-- Net present value benchmark correctness gate in Financial Math; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for net present value. The planned target `benches/net_present_value.rs` is declared in its pinned owner design, line 1072.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Verify dated vs periodic exact cases and coverage under streaming. At fixed periodic 10%, flows -100 at t0 and 121 at t2 yield NPV 0 exactly; omitting t2 produces -100 for the visible cut, which is not a qualified complete NPV. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Net present value benchmark correctness gate in Financial Math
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

**Proposed; NotRun.** At fixed periodic 10%, flows -100 at t0 and 121 at t2 yield NPV 0 exactly; omitting t2 produces -100 for the visible cut, which is not a qualified complete NPV.
