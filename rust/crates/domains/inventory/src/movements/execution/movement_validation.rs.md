<!-- Movement validation evidence reader; planned design only, no implementation claimed. -->

# Ownership

This file owns movement validation evidence reader at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

One qualified movement remains at original revision after same-operation replay.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Movement validation evidence reader
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed movement validation pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving movement validation evidence reader.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedMovementValidationEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: One qualified movement remains at original revision after same-operation replay. Verify no physical, financial or external effect.
