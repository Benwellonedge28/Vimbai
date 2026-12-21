<!-- Opaque carrier approval evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns opaque carrier approval evidence at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Absent qualified current clearance leaves administrative hold.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Opaque carrier approval evidence
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed regulatory evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving opaque carrier approval evidence.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedRegulatoryEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Absent qualified current clearance leaves administrative hold. Verify no physical, financial or external effect.
