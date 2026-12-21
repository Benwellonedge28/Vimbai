<!-- Per-measure evidence verification; planned design only, no implementation claimed. -->

# Ownership

This file owns per-measure evidence verification for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Digest success does not validate incomplete data or authorize revoked reader.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Per-measure evidence verification
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure validation records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating per-measure evidence verification.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureValidationEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Digest success does not validate incomplete data or authorize revoked reader. Verify no external send or source mutation.
