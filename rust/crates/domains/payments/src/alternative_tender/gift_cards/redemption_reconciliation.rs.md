<!-- Redemption reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Redemption reconciliation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Require coherent original members and independent applied receipts before calling resolved; mismatch persists despite equal total. Category: alternative tender / gift cards. Preserve the original redemption reconciliation observation identity independently of candidate or later status. Scope basis: scope-qualified tender role, original quantity and evidence kind.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Redemption reconciliation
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

**Proposed; NotRun.** A till reports USD 80 card acknowledgement and USD 20 cash observation; qualify only actual independent evidence for each tender. A local card or till status does not prove the combined USD 100 settled. Additional module case: Redemption reconciliation (alternative tender / gift cards): USD80 card acknowledgment plus USD20 cash observation does not confirm combined USD100 settlement; keep tender evidence independent. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this redemption reconciliation observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Require coherent original members and independent applied receipts before calling resolved; mismatch persists despite equal total.
