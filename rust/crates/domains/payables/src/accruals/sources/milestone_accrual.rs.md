<!-- Milestone accrual; planned design only, no implementation claimed. -->

# Ownership

This file owns Milestone accrual evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Distinguish modeled due milestone from independently observed attainment with exact quantity. Category: accruals / sources. Preserve the original milestone accrual observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Milestone accrual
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

**Proposed; NotRun.** Record a USD 100 qualified accrual and receive an invoice matching the same fact. Correlate it before reversal or replacement so the reporting view never counts USD 200 from one obligation. Additional module case: Milestone accrual (accruals / sources): A USD100 invoice plus a USD100 accrual for the same obligation cannot show USD200 due. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this milestone accrual observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Distinguish modeled due milestone from independently observed attainment with exact quantity.
