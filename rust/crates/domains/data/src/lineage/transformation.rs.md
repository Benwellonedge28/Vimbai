<!-- Transformation revision provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns transformation revision provenance for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Matching transform output does not prove source rows belonged to tenant.

# Integration

~~~text
Scoped data evidence owner
   ↓
Transformation revision provenance
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed transformation records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating transformation revision provenance.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteTransformationEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Matching transform output does not prove source rows belonged to tenant. Verify no external send or source mutation.
