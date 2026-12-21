<!-- Comparable cohort qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns comparable cohort qualification for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Changing cohort between periods prevents growth assertion until aligned.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Comparable cohort qualification
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed semi additive records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating comparable cohort qualification.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteSemiAdditiveEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Changing cohort between periods prevents growth assertion until aligned. Verify no external send or source mutation.
