<!-- Regression benchmark correctness gate in Statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolated correctness gate and measurements for regression. The planned target `benches/regression.rs` is declared in its pinned owner design, line 1674.

# Does not own

This file does not own production mutation, declaring a release, authorization, or defaulting an unresolved fixture to success.

# Invariants

Record stable feature order and checked conditioning. Fit y=1+2x from x=[0,1,2], y=[1,3,5] and recover intercept 1, coefficient 2. A constant-x companion dataset cannot claim uniquely qualified slope. Timing is evidence only after this correctness gate passes.

# Integration

~~~text
Pinned synthetic dataset and applicable edition/method
   ↓
Regression benchmark correctness gate in Statistics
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

**Proposed; NotRun.** Fit y=1+2x from x=[0,1,2], y=[1,3,5] and recover intercept 1, coefficient 2. A constant-x companion dataset cannot claim uniquely qualified slope.
