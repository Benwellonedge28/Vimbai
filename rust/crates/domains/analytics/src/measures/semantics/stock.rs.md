<!-- Stock status quantity metric; planned design only, no implementation claimed. -->

# Ownership

This file owns stock status quantity metric for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Seven accepted plus three pending not ten accepted.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Stock status quantity metric
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed stock records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating stock status quantity metric.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteStockEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Seven accepted plus three pending not ten accepted. Verify no external send or source mutation.
