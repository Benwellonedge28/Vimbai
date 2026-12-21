<!-- Duration qualifier; planned design only, no implementation claimed. -->

# Ownership

This file owns duration qualifier for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Preserve typed duration in preview independently of approval or issuance.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Duration qualifier
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed duration measure records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating duration qualifier.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteDurationMeasureEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Preserve typed duration in preview independently of approval or issuance. Verify no external send or source mutation.
