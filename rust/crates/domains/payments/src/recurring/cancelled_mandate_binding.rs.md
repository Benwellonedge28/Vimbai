<!-- Cancelled mandate binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Cancelled mandate binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Existing cancellation observation and recorded effective date remain readable, but do not change financial authority, provider state or expected payment history.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Cancelled mandate binding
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

**Proposed; NotRun.** A terminal submits the same original transaction twice after power loss. Preserve one observation. Sync may succeed while inventory and external settlement remain unverified. Additional module case: Synthetic earlier observed occurrence S-1 predates certified cancellation at S-2. Read original S-1 intact and leave later missing S-3 independent.
