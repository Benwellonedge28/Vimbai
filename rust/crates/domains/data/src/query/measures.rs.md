<!-- Query measure evidence status; planned design only, no implementation claimed. -->

# Ownership

This file owns query measure evidence status for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Explicit verified empty differs from legacy no-data response.

# Integration

~~~text
Scoped data evidence owner
   ↓
Query measure evidence status
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measures records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating query measure evidence status.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasuresEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Explicit verified empty differs from legacy no-data response. Verify no external send or source mutation.
