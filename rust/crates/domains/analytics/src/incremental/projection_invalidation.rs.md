<!-- Projection staleness transition; planned design only, no implementation claimed. -->

# Ownership

This file owns projection staleness transition for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Refresh live after missing event8 resolved without changing issued snapshot.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Projection staleness transition
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed projection invalidation records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating projection staleness transition.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteProjectionInvalidationEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Refresh live after missing event8 resolved without changing issued snapshot. Verify no external send or source mutation.
