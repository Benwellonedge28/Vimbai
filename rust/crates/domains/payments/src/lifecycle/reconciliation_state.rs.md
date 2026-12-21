<!-- Reconciliation state; planned design only, no implementation claimed. -->

# Ownership

This file owns Reconciliation state evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Require coherent original members and independent applied receipts before calling resolved; mismatch persists despite equal total. Category: lifecycle. Preserve the original reconciliation state observation identity independently of candidate or later status. Scope basis: independent scope, original occurrence and stage-specific evidence.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Reconciliation state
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

**Proposed; NotRun.** Register a synthetic receipt source and record acknowledgement. It is still neither authorized payment nor settled and cannot invoke any provider action. Additional module case: Reconciliation state (lifecycle): Show registered synthetic source and acknowledgment without authorizing, settling, or invoking provider action. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this reconciliation state observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Require coherent original members and independent applied receipts before calling resolved; mismatch persists despite equal total.
