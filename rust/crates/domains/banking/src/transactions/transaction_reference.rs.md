<!-- Transaction reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Transaction reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Retain both raw and profile-normalized reference; allow shared nonunique references and never treat a memo as external identity. Category: transactions. Preserve the original transaction reference observation identity independently of candidate or later status. Scope basis: qualified original transaction and recorded booking/value-date roles.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Transaction reference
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Additional module case: BT77-03 (NotRun): Import distinct USD 20 transactions with identical memo and value day but different authoritative IDs. Expected: Both remain eligible; fingerprint equivalence alone cannot silently coalesce them. BT77-04 (NotRun): Reconcile one USD 40 statement line against two eligible cashbook rows with the same reference. Expected: Return ambiguity with neither row reserved or matched until an exact candidate set is authorized. Keep the expected transaction reference observation outcome scoped to that original subject.
