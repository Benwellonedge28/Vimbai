<!-- Presentation currency binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Presentation currency binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Preserve original denomination and validated directional conversion separately; rendered view cannot change source amount. Category: currency. Preserve the original presentation currency binding observation identity independently of candidate or later status. Scope basis: native currency and exact declared source precision.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Presentation currency binding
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

**Proposed; NotRun.** Two equal-value rows with different original scoped identities remain distinct; repeating same import cannot double count. Invalid precision must stay explicit rather than round into acceptance. Additional module case: Presentation currency binding (currency): Same-value rows with distinct scoped identities remain distinct; original import replay adds nothing and invalid precision stays explicit. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this presentation currency binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Preserve original denomination and validated directional conversion separately; rendered view cannot change source amount.
