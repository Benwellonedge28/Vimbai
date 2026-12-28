<!-- Adaptive workers evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the adaptive workers fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/parallelism/adaptive_workers.rs` at line 512.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Change worker count within effective limits using measured pressure; preserve serial-key order during resize.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Adaptive workers evidence contract
   ↓
The scoped evidence consumer and proposed regression harness
~~~

# Scalability

Use provisioned processing budgets; show unfinished coverage rather than changing a prior qualified record.

# Determinism

Freeze the scoped observation and owner version before comparing; stable identifiers distinguish original and later evidence.

# Resource safety

Use bounded safe Rust fixtures with isolated in-process resources and no live provider calls.

# Errors

Distinguish unsupported input, incomplete coverage, conflicting result and unavailable source evidence.

# Serialization

Keep stable record identity, scope, observed edition and explicit outcome separate; unknown does not encode success.

# Testing

**Proposed; NotRun.** Set a mock budget allowing two workers then shrink to one. Existing completed outcomes stand; the next batch stays within the new bound and unserved work remains queued.
