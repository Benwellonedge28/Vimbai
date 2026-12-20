<!-- Measure unit and exact Money role; planned design only, no implementation claimed. -->

# Ownership

This file owns measure unit and exact money role for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Do not coerce mixed currency basket into single amount.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Measure unit and exact Money role
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure unit records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating measure unit and exact money role.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureUnitEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Do not coerce mixed currency basket into single amount. Verify no external send or source mutation.
