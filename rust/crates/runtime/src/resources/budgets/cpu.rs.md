<!-- Cpu evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the cpu fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/resources/budgets/cpu.rs` at line 653.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Charge the admitted execution class and measured service separately; quota exhaustion defers safe work, not durable checks.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Cpu evidence contract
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

**Proposed; NotRun.** A declared CPU budget and observed consumption may come from different sample cuts. Do not compute current remaining capacity unless matching source and cut are known.
