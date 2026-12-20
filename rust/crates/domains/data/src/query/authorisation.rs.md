<!-- Projection entitlement evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns projection entitlement evidence for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Revoked actor sees neither report metadata nor protected content.

# Integration

~~~text
Scoped data evidence owner
   ↓
Projection entitlement evidence
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed authorisation records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating projection entitlement evidence.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteAuthorisationEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Revoked actor sees neither report metadata nor protected content. Verify no external send or source mutation.
