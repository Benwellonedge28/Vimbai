<!-- Owner-qualified flow comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns owner-qualified flow comparison for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Qualified USD100 plus USD40 pending stay in separate buckets.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Owner-qualified flow comparison
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed flow records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating owner-qualified flow comparison.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteFlowEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Qualified USD100 plus USD40 pending stay in separate buckets. Verify no external send or source mutation.
