<!-- Capability model evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the capability model fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/resources/heterogeneous/capability_model.rs` at line 673.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Require type, precision, determinism and isolation guarantees; advertised hardware acceleration alone is not eligibility.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Capability model evidence contract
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

**Proposed; NotRun.** Two synthetic execution devices advertise the same label and different exactness capabilities. Keep observed capability and display label separate.
