<!-- Hedge ratio inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns Hedge ratio inputs evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Preserve numerator exposure and denominator instrument quantities by explicit basis; missing or zero denominator invalidates. Category: hedging. Preserve the original hedge ratio inputs observation identity independently of candidate or later status. Scope basis: hypothetical position and covered notional window.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Hedge ratio inputs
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

**Proposed; NotRun.** USD 100 plus EUR 100 remain separate unless the intended view has a qualified rate of 1.20 USD/EUR; then USD 220 is a view only, not a conversion or hedge. Additional module case: Hedge ratio inputs (hedging): Retain distinct USD and EUR originals after removing the approved view-rate evidence. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this hedge ratio inputs observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Preserve numerator exposure and denominator instrument quantities by explicit basis; missing or zero denominator invalidates.
