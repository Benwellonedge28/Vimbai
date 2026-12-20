<!-- Direction-aware percent comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns direction-aware percent comparison for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

50 percent above median does not imply percent rank.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Direction-aware percent comparison
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed percentage records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating direction-aware percent comparison.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompletePercentageEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: 50 percent above median does not imply percent rank. Verify no external send or source mutation.
