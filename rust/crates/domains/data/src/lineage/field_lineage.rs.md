<!-- Typed field origin; planned design only, no implementation claimed. -->

# Ownership

This file owns typed field origin for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Field from wrong tenant remains distinct under coincident record keys.

# Integration

~~~text
Scoped data evidence owner
   ↓
Typed field origin
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed field lineage records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating typed field origin.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteFieldLineageEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Field from wrong tenant remains distinct under coincident record keys. Verify no external send or source mutation.
