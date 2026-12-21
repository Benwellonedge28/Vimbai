<!-- Contribution units; planned design only, no implementation claimed. -->

# Ownership

This file owns Contribution units evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Keep expected contribution, observed receipt, restrictions and applied credit as separate evidence fields. Category: instruments / member units. Preserve the original contribution units observation identity independently of candidate or later status. Scope basis: original class, issuer and independently qualified status.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Contribution units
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

**Proposed; NotRun.** A share certificate draft and a proposed holder change do not increase verified shares or give access to the Book. Additional module case: Contribution units (instruments / member units): Keep a draft action from becoming issued rights or permissions. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this contribution units observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Keep expected contribution, observed receipt, restrictions and applied credit as separate evidence fields.
