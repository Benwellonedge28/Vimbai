<!-- Unit and currency evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns unit and currency evidence for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Maintain USD100 and EUR100 basket and qualified translated view separately.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Unit and currency evidence
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure unit records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating unit and currency evidence.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureUnitEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Maintain USD100 and EUR100 basket and qualified translated view separately. Verify no external send or source mutation.
