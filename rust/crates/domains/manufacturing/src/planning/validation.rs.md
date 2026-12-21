<!-- Planning interval evidence validation; planned design only, no implementation claimed. -->

# Ownership

This file owns planning interval evidence validation at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

One approved interval cannot support two committed reservations.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Planning interval evidence validation
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed validation pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving planning interval evidence validation.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedValidationEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: One approved interval cannot support two committed reservations. Verify no physical, financial or external effect.
