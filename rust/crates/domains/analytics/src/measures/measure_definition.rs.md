<!-- Acyclic measure dependency definition; planned design only, no implementation claimed. -->

# Ownership

This file owns acyclic measure dependency definition for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Reject A→B→A without evaluating either dependency.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Acyclic measure dependency definition
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure definition records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating acyclic measure dependency definition.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureDefinitionEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Reject A→B→A without evaluating either dependency. Verify no external send or source mutation.
