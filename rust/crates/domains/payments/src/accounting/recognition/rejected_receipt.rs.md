<!-- Rejected receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns Rejected receipt evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Treat owner rejection and unknown result as independent; neither permits a new operation automatically. Category: accounting / recognition. Preserve the original rejected receipt observation identity independently of candidate or later status. Scope basis: original payment fact and independent accounting or ledger result.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Rejected receipt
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

**Proposed; NotRun.** An approved evidence link references a ledger intent but reply has been lost. Verify the owner using original scoped operation before assigning posted; never resubmit as a new journal. Additional module case: Rejected receipt (accounting / recognition): A ledger intent with lost reply must resolve by original scoped posting receipt, never submit a new journal. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this rejected receipt observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Treat owner rejection and unknown result as independent; neither permits a new operation automatically.
