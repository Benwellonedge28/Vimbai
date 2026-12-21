<!-- Prevent average-of-percentages fallback; planned design only, no implementation claimed. -->

# Ownership

This file owns prevent average-of-percentages fallback for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Nonadditive cohort percentages cannot be summed or averaged as total coverage.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Prevent average-of-percentages fallback
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed non additive records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating prevent average-of-percentages fallback.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteNonAdditiveEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Nonadditive cohort percentages cannot be summed or averaged as total coverage. Verify no external send or source mutation.
