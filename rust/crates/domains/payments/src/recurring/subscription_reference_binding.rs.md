<!-- Subscription reference binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Subscription reference binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Prior subscription contract reference and exact original qualified observation stay scoped; subscription isn't settlement or authority.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Subscription reference binding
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

**Proposed; NotRun.** A terminal submits the same original transaction twice after power loss. Preserve one observation. Sync may succeed while inventory and external settlement remain unverified. Additional module case: Original USD23 schedule survives upgrade, but first USD26 expected occurrence belongs only to newer edition; cannot rewrite original confirmed USD23.
