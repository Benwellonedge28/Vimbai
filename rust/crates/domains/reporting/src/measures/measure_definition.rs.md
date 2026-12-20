<!-- Measure dependency mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns measure dependency mapping for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

A→B→A definition cycle stops before source acquisition.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Measure dependency mapping
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure definition records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating measure dependency mapping.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureDefinitionEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: A→B→A definition cycle stops before source acquisition. Verify no external send or source mutation.
