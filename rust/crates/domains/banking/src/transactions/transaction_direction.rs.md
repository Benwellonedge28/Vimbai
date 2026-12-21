<!-- Transaction direction; planned design only, no implementation claimed. -->

# Ownership

This file owns Transaction direction evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Derive signed magnitude from the declared provider convention once and surface a sign contradiction with explicit debit-credit fields. Category: transactions. Preserve the original transaction direction observation identity independently of candidate or later status. Scope basis: qualified original transaction and recorded booking/value-date roles.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Transaction direction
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Additional module case: BT77-05 (NotRun): Submit an exact USD 25 candidate and a EUR 25 candidate at the same reference. Expected: Reject cross-currency matching without an approved exact linkage and preserve original observations. Keep the expected transaction direction observation outcome scoped to that original subject.
