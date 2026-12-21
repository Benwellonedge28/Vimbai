<!-- Aggregation receipt classification; planned design only, no implementation claimed. -->

# Ownership

This file owns aggregation receipt classification for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Posted USD100 and pending USD25 remain separate channels.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Aggregation receipt classification
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed aggregation binding records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating aggregation receipt classification.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteAggregationBindingEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Posted USD100 and pending USD25 remain separate channels. Verify no external send or source mutation.
