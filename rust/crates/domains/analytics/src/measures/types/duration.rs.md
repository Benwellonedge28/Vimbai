<!-- Duration measure compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns duration measure compatibility for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Do not combine monetary amount with duration by coercion.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Duration measure compatibility
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed duration records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating duration measure compatibility.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteDurationEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Do not combine monetary amount with duration by coercion. Verify no external send or source mutation.
