<!-- Storage evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the storage fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/resources/discovery/storage.rs` at line 637.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Separate writable free bytes, reserved headroom and volume identity; free space in another volume is not substitutable.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Storage evidence contract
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

**Proposed; NotRun.** Two mock storage resources display the same label but each reports an independent estimate. Preserve each measurement's time and scope.
