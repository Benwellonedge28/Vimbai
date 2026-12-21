<!-- Definition promotion eligibility metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns definition promotion eligibility metadata for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Cycles block before reading data; valid preview stays unissued.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Definition promotion eligibility metadata
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed definition publication records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating definition promotion eligibility metadata.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteDefinitionPublicationEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Cycles block before reading data; valid preview stays unissued. Verify no external send or source mutation.
