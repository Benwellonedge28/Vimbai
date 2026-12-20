<!-- Reference to original currency values; planned design only, no implementation claimed. -->

# Ownership

This file owns reference to original currency values for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Store qualified quote provenance separately from untouched source values.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Reference to original currency values
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed source measure binding records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating reference to original currency values.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteSourceMeasureBindingEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Store qualified quote provenance separately from untouched source values. Verify no external send or source mutation.
