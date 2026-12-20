<!-- Continuation scope verification; planned design only, no implementation claimed. -->

# Ownership

This file owns continuation scope verification for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Cursor from one dataset cannot be applied to similarly named other dataset.

# Integration

~~~text
Scoped data evidence owner
   ↓
Continuation scope verification
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed pagination records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating continuation scope verification.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompletePaginationEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Cursor from one dataset cannot be applied to similarly named other dataset. Verify no external send or source mutation.
