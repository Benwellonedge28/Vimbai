<!-- Intercompany netting; planned design only, no implementation claimed. -->

# Ownership

This file owns Intercompany netting evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Display net view only over eligible components and exact currencies with approved basis; preserve gross constituent links. Category: group treasury. Preserve the original intercompany netting observation identity independently of candidate or later status. Scope basis: group participant, currency and cut.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Intercompany netting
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

**Proposed; NotRun.** Fiscal-year F2 input must not overwrite the F1 original for the same sovereign entity. Two USD 100 balances linked to the wrong periods cannot reconcile. Additional module case: Intercompany netting (group treasury): Advance fiscal edition and preserve the requested historical cut. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this intercompany netting observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Display net view only over eligible components and exact currencies with approved basis; preserve gross constituent links.
