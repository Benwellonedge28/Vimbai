<!-- Measure type compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns measure type compatibility for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Type mismatch at planning blocks heterogeneous addition.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Measure type compatibility
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure type records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating measure type compatibility.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureTypeEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Type mismatch at planning blocks heterogeneous addition. Verify no external send or source mutation.
