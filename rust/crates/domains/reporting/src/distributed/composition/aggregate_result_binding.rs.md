<!-- Partial aggregate classification; planned design only, no implementation claimed. -->

# Ownership

This file owns partial aggregate classification for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

A failed part of 501 records is neither zero nor an issued report.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Partial aggregate classification
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed aggregate result binding records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating partial aggregate classification.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteAggregateResultBindingEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: A failed part of 501 records is neither zero nor an issued report. Verify no external send or source mutation.
