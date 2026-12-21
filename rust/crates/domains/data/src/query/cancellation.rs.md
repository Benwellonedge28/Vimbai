<!-- Cancelled evaluation result state; planned design only, no implementation claimed. -->

# Ownership

This file owns cancelled evaluation result state for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Cancellation cannot turn unobserved rows into verified empty.

# Integration

~~~text
Scoped data evidence owner
   ↓
Cancelled evaluation result state
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed cancellation records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating cancelled evaluation result state.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteCancellationEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Cancellation cannot turn unobserved rows into verified empty. Verify no external send or source mutation.
