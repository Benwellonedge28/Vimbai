<!-- Cross-partition visibility evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns cross-partition visibility evidence for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Do not qualify when one complete partition belongs to another tenant.

# Integration

~~~text
Scoped data evidence owner
   ↓
Cross-partition visibility evidence
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed publication barrier records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating cross-partition visibility evidence.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompletePublicationBarrierEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Do not qualify when one complete partition belongs to another tenant. Verify no external send or source mutation.
