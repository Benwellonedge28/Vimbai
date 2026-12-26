<!-- Progress evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the progress fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/execution/long_running/progress.rs` at line 484.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Publish monotonically increasing checkpoint ordinal per attempt, but do not infer the number of committed effects from progress percentages.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Progress evidence contract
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

**Proposed; NotRun.** A replayed progress sample arrives with older ordinal and higher percentage. Keep current monotonic checkpoint ordinal and retain prior observation as historical only.
