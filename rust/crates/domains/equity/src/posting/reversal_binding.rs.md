<!-- Reversal binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Reversal binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

A posted reversal requires independent qualified original and new receipt IDs; observing proposal does not affect source. Category: posting. Preserve the original reversal binding observation identity independently of candidate or later status. Scope basis: authoritative ledger result linked to original financial proposal.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Reversal binding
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

**Proposed; NotRun.** A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled. Additional module case: Reversal binding (posting): Keep report generation separate from settlement and accounting evidence. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this reversal binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: A posted reversal requires independent qualified original and new receipt IDs; observing proposal does not affect source.
