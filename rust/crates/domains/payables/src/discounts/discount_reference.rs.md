<!-- Discount reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Discount reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Link original scoped creditor's discount record and term edition; repeated code under another invoice is not same qualification. Category: discounts. Preserve the original discount reference observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Discount reference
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

**Proposed; NotRun.** A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct. Additional module case: Discount reference (discounts): One authorized USD100 liability keeps identical original creditor and key on replay, never duplicating the obligation. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this discount reference observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Link original scoped creditor's discount record and term edition; repeated code under another invoice is not same qualification.
