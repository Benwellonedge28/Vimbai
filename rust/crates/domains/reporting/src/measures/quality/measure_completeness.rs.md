<!-- Measure coverage check; planned design only, no implementation claimed. -->

# Ownership

This file owns measure coverage check for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Capture all 501 records on complete run, not when one page fails.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Measure coverage check
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure completeness records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating measure coverage check.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureCompletenessEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Capture all 501 records on complete run, not when one page fails. Verify no external send or source mutation.
