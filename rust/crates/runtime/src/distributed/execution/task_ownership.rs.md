<!-- Task ownership evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the task ownership fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/distributed/execution/task_ownership.rs` at line 971.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

A remote claim is exclusive only when committed by authoritative provider; local observation of claim is provisional.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Task ownership evidence contract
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

**Proposed; NotRun.** A historical result identifies old worker W1 and a new observation identifies W2. Preserve attribution and do not allow the later observation to prove the earlier owner effect.
