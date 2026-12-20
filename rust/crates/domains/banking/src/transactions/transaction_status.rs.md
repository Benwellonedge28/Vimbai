<!-- Transaction status; planned design only, no implementation claimed. -->

# Ownership

This file owns Transaction status evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Preserve externally observed lifecycle transitions separately from internal match, posting and reconciliation states. Category: transactions. Preserve the original transaction status observation identity independently of candidate or later status. Scope basis: qualified original transaction and recorded booking/value-date roles.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Transaction status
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Additional module case: BT77-02 (NotRun): Import two observations with same external transaction key and different amount under the same provider account namespace. Expected: Preserve both payload witnesses in a conflict and commit neither as an additional economic event. BT77-11 (NotRun): Only USD debit evidence arrives for a USD-to-EUR movement. Expected: Show unmatched leg or in-transit status with no inferred FX, completion, or EUR availability. Keep the expected transaction status observation outcome scoped to that original subject.
