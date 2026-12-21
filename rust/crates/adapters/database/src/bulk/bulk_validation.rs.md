<!-- Bulk validation evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the bulk validation fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/bulk/bulk_validation.rs` at line 2865.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Three fixture rows include valid, missing and unsupported values

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Bulk validation evidence contract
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

**Proposed; NotRun.** Three fixture rows include valid, missing and unsupported values. Report one admitted shape and two distinct refusals, with no assumed commit.
