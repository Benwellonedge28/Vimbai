<!-- Export authorisation; planned design only, no implementation claimed. -->

# Ownership

This file owns Export authorisation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

For export authorisation, enforce data-use scope and current authorization at the destination. An eligible source or locally cached record does not imply redistribution rights.

# Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Export authorisation
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

# Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

# Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

# Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

# Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

# Testing

**Proposed; NotRun.** An unevaluated performance series is not displayed as 0%; revoking access removes even stale titles from a qualified view. Additional module case: Export authorisation: Remove a required input and keep unknown distinct from zero; recheck audience on resumed read. Expected for this module: For export authorisation, enforce data-use scope and current authorization at the destination. An eligible source or locally cached record does not imply redistribution rights.
