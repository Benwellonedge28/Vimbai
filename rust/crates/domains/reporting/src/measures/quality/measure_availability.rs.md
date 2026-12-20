<!-- Unavailable measure classification; planned design only, no implementation claimed. -->

# Ownership

This file owns unavailable measure classification for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Partial pages do not render missing value as zero.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Unavailable measure classification
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure availability records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating unavailable measure classification.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureAvailabilityEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Partial pages do not render missing value as zero. Verify no external send or source mutation.
