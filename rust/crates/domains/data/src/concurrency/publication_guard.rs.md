<!-- Scoped dataset visibility fence; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped dataset visibility fence for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Wrong tenant field blocks promoting a complete-looking snapshot.

# Integration

~~~text
Scoped data evidence owner
   ↓
Scoped dataset visibility fence
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed publication guard records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating scoped dataset visibility fence.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompletePublicationGuardEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Wrong tenant field blocks promoting a complete-looking snapshot. Verify no external send or source mutation.
