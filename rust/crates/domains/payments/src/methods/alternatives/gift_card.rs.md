<!-- Gift card; planned design only, no implementation claimed. -->

# Ownership

This file owns Gift card evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Keep recorded instrument category and independently observed uses separate from original face value. No issuance, activation or redemption. Category: methods / alternatives. Preserve the original gift card observation identity independently of candidate or later status.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Gift card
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

**Proposed; NotRun.** A till reports USD 80 card acknowledgement and USD 20 cash observation; qualify only actual independent evidence for each tender. A local card or till status does not prove the combined USD 100 settled. Additional module case: Gift card (methods / alternatives): USD80 card acknowledgment plus USD20 cash observation does not confirm combined USD100 settlement; keep tender evidence independent. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this gift card observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Keep recorded instrument category and independently observed uses separate from original face value. No issuance, activation or redemption.
