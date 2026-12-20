<!-- Cost centre context; planned design only, no implementation claimed. -->

# Ownership

This file owns cost centre context at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Same rate and amount across centres do not establish invoice linkage.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Cost centre context
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed cost centre reference pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving cost centre context.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedCostCentreReferenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Same rate and amount across centres do not establish invoice linkage. Verify no physical, financial or external effect.
