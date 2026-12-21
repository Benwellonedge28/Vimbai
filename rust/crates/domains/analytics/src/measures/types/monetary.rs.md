<!-- Currency basket preservation; planned design only, no implementation claimed. -->

# Ownership

This file owns currency basket preservation for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Approved rate produces USD220 variant without rewriting USD100 and EUR100.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Currency basket preservation
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed monetary records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating currency basket preservation.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMonetaryEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Approved rate produces USD220 variant without rewriting USD100 and EUR100. Verify no external send or source mutation.
