<!-- Scoped distinct fixture count; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped distinct fixture count for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Qualified pages cover 501 matching records and changed filters invalidate cursor.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Scoped distinct fixture count
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed distinct count records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating scoped distinct fixture count.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteDistinctCountEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Qualified pages cover 501 matching records and changed filters invalidate cursor. Verify no external send or source mutation.
