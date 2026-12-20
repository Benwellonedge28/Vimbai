<!-- Missed payment; planned design only, no implementation claimed. -->

# Ownership

This file owns Missed payment evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Expected observation with no receipt remains unknown unless there is independent existing missing-occurrence evidence; no automated recovery.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Missed payment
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

**Proposed; NotRun.** A terminal submits the same original transaction twice after power loss. Preserve one observation. Sync may succeed while inventory and external settlement remain unverified. Additional module case: Saturday USD30 schedule with missing provider feed leaves unknown; an explicit qualified missing record changes only displayed exception label.
