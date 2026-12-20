<!-- Withholding binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Withholding binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Store independently sourced deduction basis separately from gross and net entitlement; no filing, remittance or legal conclusion. Category: distributions / settlement. Preserve the original withholding binding observation identity independently of candidate or later status. Scope basis: issuer, eligible class, declared base and originating receipt.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Withholding binding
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

**Proposed; NotRun.** Legacy paid status for USD100 with USD60 verified leaves USD40 unsettled; no separate posting is inferred from a journal-text field. Additional module case: Withholding binding (distributions / settlement): Legacy paid100 alone cannot hide the actual verified60 and open40. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this withholding binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Store independently sourced deduction basis separately from gross and net entitlement; no filing, remittance or legal conclusion.
