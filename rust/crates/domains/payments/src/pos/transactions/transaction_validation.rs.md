<!-- Transaction validation; planned design only, no implementation claimed. -->

# Ownership

This file owns Transaction validation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Return exact cause and source link without widening evidence visibility. Invalid evidence never qualifies a partial result. Category: pos / transactions. Preserve the original transaction validation observation identity independently of candidate or later status. Scope basis: original till session, native tender and independent source confirmation.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Transaction validation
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

**Proposed; NotRun.** A terminal submits the same original transaction twice after power loss. Preserve one observation. Sync may succeed while inventory and external settlement remain unverified. Additional module case: Transaction validation (pos / transactions): After power loss original terminal record replay retains one observation; no inference of stock or financial settlement. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this transaction validation observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Return exact cause and source link without widening evidence visibility. Invalid evidence never qualifies a partial result.
