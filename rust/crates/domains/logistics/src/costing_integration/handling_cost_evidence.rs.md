<!-- Handling cost evidence metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns handling cost evidence metadata at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Cost attribution needs separate source receipt and no physical procedure.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Handling cost evidence metadata
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed handling cost evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving handling cost evidence metadata.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedHandlingCostEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Cost attribution needs separate source receipt and no physical procedure. Verify no physical, financial or external effect.
