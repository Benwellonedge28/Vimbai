<!-- Percent measure display inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns percent measure display inputs for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Choose locale formatting without rewriting exact source measure.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Percent measure display inputs
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed percentage measure records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating percent measure display inputs.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompletePercentageMeasureEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Choose locale formatting without rewriting exact source measure. Verify no external send or source mutation.
