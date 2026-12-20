<!-- Qualified meter observation proof; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified meter observation proof at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Zero observed reading is distinct from absent reporting.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Qualified meter observation proof
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed energy usage evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving qualified meter observation proof.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedEnergyUsageEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Zero observed reading is distinct from absent reporting. Verify no physical, financial or external effect.
