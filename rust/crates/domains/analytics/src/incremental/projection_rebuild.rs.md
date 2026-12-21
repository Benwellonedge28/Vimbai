<!-- Rebuild coverage reader; planned design only, no implementation claimed. -->

# Ownership

This file owns rebuild coverage reader for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Rebuild from original cut does not advance beyond unresolved event8.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Rebuild coverage reader
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed projection rebuild records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating rebuild coverage reader.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteProjectionRebuildEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Rebuild from original cut does not advance beyond unresolved event8. Verify no external send or source mutation.
