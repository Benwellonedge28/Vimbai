<!-- Money basis separation; planned design only, no implementation claimed. -->

# Ownership

This file owns money basis separation for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Keep exact original USD and EUR amounts alongside qualified conversion.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Money basis separation
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed monetary measure records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating money basis separation.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMonetaryMeasureEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Keep exact original USD and EUR amounts alongside qualified conversion. Verify no external send or source mutation.
