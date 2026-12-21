<!-- Accounting reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Accounting reconciliation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Require coherent original members and independent applied receipts before calling resolved; mismatch persists despite equal total. Category: accounting / verification. Preserve the original accounting reconciliation observation identity independently of candidate or later status. Scope basis: original payment fact and independent accounting or ledger result.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Accounting reconciliation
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

**Proposed; NotRun.** An approved evidence link references a ledger intent but reply has been lost. Verify the owner using original scoped operation before assigning posted; never resubmit as a new journal. Additional module case: Accounting reconciliation (accounting / verification): A ledger intent with lost reply must resolve by original scoped posting receipt, never submit a new journal. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this accounting reconciliation observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Require coherent original members and independent applied receipts before calling resolved; mismatch persists despite equal total.
