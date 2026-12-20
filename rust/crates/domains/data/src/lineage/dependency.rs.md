<!-- Dataset dependency linkage; planned design only, no implementation claimed. -->

# Ownership

This file owns dataset dependency linkage for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Missing or mismatched owner edge prevents verified read.

# Integration

~~~text
Scoped data evidence owner
   ↓
Dataset dependency linkage
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed dependency records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating dataset dependency linkage.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteDependencyEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Missing or mismatched owner edge prevents verified read. Verify no external send or source mutation.
