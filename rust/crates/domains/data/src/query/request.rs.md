<!-- Scoped request evidence record; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped request evidence record for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Revoked actor cannot reread metadata from approved request cache.

# Integration

~~~text
Scoped data evidence owner
   ↓
Scoped request evidence record
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed request records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating scoped request evidence record.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteRequestEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Revoked actor cannot reread metadata from approved request cache. Verify no external send or source mutation.
