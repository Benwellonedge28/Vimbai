<!-- Origin evidence reader; planned design only, no implementation claimed. -->

# Ownership

This file owns origin evidence reader for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Two equally named cohorts have different source authorities.

# Integration

~~~text
Scoped data evidence owner
   ↓
Origin evidence reader
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed origin records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating origin evidence reader.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteOriginEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Two equally named cohorts have different source authorities. Verify no external send or source mutation.
