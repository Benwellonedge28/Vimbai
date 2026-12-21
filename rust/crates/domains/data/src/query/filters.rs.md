<!-- Versioned scoped filters; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned scoped filters for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Equal labels in different datasets do not permit filter reuse.

# Integration

~~~text
Scoped data evidence owner
   ↓
Versioned scoped filters
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed filters records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating versioned scoped filters.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteFiltersEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Equal labels in different datasets do not permit filter reuse. Verify no external send or source mutation.
