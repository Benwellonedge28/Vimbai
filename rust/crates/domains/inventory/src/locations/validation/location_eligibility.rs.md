<!-- Location eligibility metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns location eligibility metadata at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

A location supporting consigned stock does not automatically grant owned allocation.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Location eligibility metadata
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed location eligibility pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving location eligibility metadata.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedLocationEligibilityEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: A location supporting consigned stock does not automatically grant owned allocation. Verify no physical, financial or external effect.
