<!-- Measure stable reference; planned design only, no implementation claimed. -->

# Ownership

This file owns measure stable reference for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Different entities with equal totals retain distinct references.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Measure stable reference
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure reference records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating measure stable reference.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureReferenceEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Different entities with equal totals retain distinct references. Verify no external send or source mutation.
