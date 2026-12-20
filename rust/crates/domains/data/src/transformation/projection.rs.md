<!-- Projection visibility evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns projection visibility evidence for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Withhold cached metadata after revocation even if rendering completed.

# Integration

~~~text
Scoped data evidence owner
   ↓
Projection visibility evidence
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed projection records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating projection visibility evidence.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteProjectionEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Withhold cached metadata after revocation even if rendering completed. Verify no external send or source mutation.
