<!-- Exact count and coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns exact count and coverage for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

501 matching rows must include verified page after prior boundary.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Exact count and coverage
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed count records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating exact count and coverage.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteCountEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: 501 matching rows must include verified page after prior boundary. Verify no external send or source mutation.
