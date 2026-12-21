<!-- Facility scope review; planned design only, no implementation claimed. -->

# Ownership

This file owns facility scope review at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Authorized Book without matching site proof cannot qualify release.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Facility scope review
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed validation pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving facility scope review.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedValidationEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Authorized Book without matching site proof cannot qualify release. Verify no physical, financial or external effect.
