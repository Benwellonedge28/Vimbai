<!-- Internal rate of return benchmark correctness gate in Financial Math; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for internal rate of return. The planned target `benches/internal_rate_of_return.rs` is declared in its pinned owner design, line 1073.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Benchmark ambiguity and converged cases with residual parity. Use periodic cashflows [-100,230,-132], whose two positive rates are 10% and 20%; verify zero residual at both and do not select one unique root without an explicit selection policy. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Internal rate of return benchmark correctness gate in Financial Math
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

**Proposed; NotRun.** Use periodic cashflows [-100,230,-132], whose two positive rates are 10% and 20%; verify zero residual at both and do not select one unique root without an explicit selection policy.
