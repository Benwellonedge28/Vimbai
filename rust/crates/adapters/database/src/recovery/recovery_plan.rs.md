<!-- Recovery plan evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery plan fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/recovery/recovery_plan.rs` at line 2356.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Stage repair writes separately from original store; authorize exact scope and classify unresolved effects.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Recovery plan evidence contract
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

**Proposed; NotRun.** A synthetic recovery plan contains three required observations but initially has only two. Remain unqualified and do not report a provider effect from a plan.
