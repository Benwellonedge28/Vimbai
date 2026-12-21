<!-- Issue and consumption evidence consistency; planned design only, no implementation claimed. -->

# Ownership

This file owns issue and consumption evidence consistency at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Unused two stay open until independent disposition.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Issue and consumption evidence consistency
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed validation pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving issue and consumption evidence consistency.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedValidationEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Unused two stay open until independent disposition. Verify no physical, financial or external effect.
