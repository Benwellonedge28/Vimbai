<!-- Stock policy evidence reference; planned design only, no implementation claimed. -->

# Ownership

This file owns stock policy evidence reference at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Owned reservations cannot borrow available consigned units.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Stock policy evidence reference
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed stock policy binding pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving stock policy evidence reference.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedStockPolicyBindingEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Owned reservations cannot borrow available consigned units. Verify no physical, financial or external effect.
