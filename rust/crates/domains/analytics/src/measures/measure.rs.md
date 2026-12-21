<!-- Typed analytical measure; planned design only, no implementation claimed. -->

# Ownership

This file owns typed analytical measure for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Reject sum of a duration and a monetary amount.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Typed analytical measure
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating typed analytical measure.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Reject sum of a duration and a monetary amount. Verify no external send or source mutation.
