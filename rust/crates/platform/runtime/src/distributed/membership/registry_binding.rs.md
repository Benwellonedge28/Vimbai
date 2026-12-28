<!-- Registry binding evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the registry binding fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/distributed/membership/registry_binding.rs` at line 949.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Bind current membership assertion to organization, node and generation; observed address does not establish membership.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Registry binding evidence contract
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

**Proposed; NotRun.** A stale registry view carries node X with descriptive identity matching live node Y. Resolve exact observation edition and stable reference rather than substituting labels.
