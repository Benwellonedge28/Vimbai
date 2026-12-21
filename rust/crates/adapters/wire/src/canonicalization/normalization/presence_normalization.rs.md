<!-- Presence normalization evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the presence normalization fixture-facing evidence and scoped result shape for wire. The pinned owner design declares `src/canonicalization/normalization/presence_normalization.rs` at line 1378.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Represent omitted, explicitly null and present zero through compatible decode and re-encode; the last is a real observed zero and the first two do not gain a value.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Presence normalization evidence contract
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

**Proposed; NotRun.** Represent omitted, explicitly null and present zero through compatible decode and re-encode; the last is a real observed zero and the first two do not gain a value.
