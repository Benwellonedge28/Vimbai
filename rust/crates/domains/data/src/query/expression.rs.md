<!-- Typed query expression result shape; planned design only, no implementation claimed. -->

# Ownership

This file owns typed query expression result shape for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Missing source evaluation is not numerical zero.

# Integration

~~~text
Scoped data evidence owner
   ↓
Typed query expression result shape
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed expression records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating typed query expression result shape.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteExpressionEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Missing source evaluation is not numerical zero. Verify no external send or source mutation.
