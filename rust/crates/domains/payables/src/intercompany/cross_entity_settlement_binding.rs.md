<!-- Cross entity settlement binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Cross entity settlement binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Require exact native amount role and scoped original external receipt before showing observed settlement. Applied, posted and recorded status remains separate. Category: intercompany. Preserve the original cross entity settlement binding observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Cross entity settlement binding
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. Additional module case: Cross entity settlement binding (intercompany): USD30 observed does not reduce USD100 due until independently applied exactly once; final USD70. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this cross entity settlement binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Require exact native amount role and scoped original external receipt before showing observed settlement. Applied, posted and recorded status remains separate.
