<!-- Detention charge evidence reference; planned design only, no implementation claimed. -->

# Ownership

This file owns detention charge evidence reference at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Charge candidate needs matched qualifying evidence and does not prove payment.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Detention charge evidence reference
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed detention evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving detention charge evidence reference.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedDetentionEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Charge candidate needs matched qualifying evidence and does not prove payment. Verify no physical, financial or external effect.
