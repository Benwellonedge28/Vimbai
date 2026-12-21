<!-- Allocation policy evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the allocation policy fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/resources/memory/allocation_policy.rs` at line 664.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Reserve bytes before decoding or allocating; split work or reject without mutating owner state.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Allocation policy evidence contract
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

**Proposed; NotRun.** A proposed allowance and actual recorded grant use the same amount in one case and different stages in another. Preserve separate stage labels and one recorded observation each.
