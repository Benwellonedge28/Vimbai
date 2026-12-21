<!-- Cross currency transfer; planned design only, no implementation claimed. -->

# Ownership

This file owns Cross currency transfer evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Bind verified debit and credit by linked reference, exact source/destination amounts, approved FX and fees; never infer opposite amount.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Cross currency transfer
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. Additional module case: BT77-11 (NotRun): Only USD debit evidence arrives for a USD-to-EUR movement. Expected: Show unmatched leg or in-transit status with no inferred FX, completion, or EUR availability.
