<!-- Tenant-aware grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns tenant-aware grouping for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Same group label retains independent owner identities.

# Integration

~~~text
Scoped data evidence owner
   ↓
Tenant-aware grouping
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed grouping records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating tenant-aware grouping.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteGroupingEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Same group label retains independent owner identities. Verify no external send or source mutation.
