<!-- Legacy requests; planned design only, no implementation claimed. -->

# Ownership

This file owns Legacy requests evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Record request edition and canonical origin; no evidence allows a historic request to replay external side effects. Category: compatibility. Preserve the original legacy requests observation identity independently of candidate or later status.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Legacy requests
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

**Proposed; NotRun.** Equal totals with different currency and fiscal-year associations fail qualification. Existing readers remain active until reviewed scoped mappings reconcile. Additional module case: Legacy requests (compatibility): Swap equal-value source associations and reject historical reconciliation. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this legacy requests observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Record request edition and canonical origin; no evidence allows a historic request to replay external side effects.
