<!-- Supplier statement binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Supplier statement binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Statement attachment underlying creditor, currency and original invoice links required; same reported net cannot fix wrong links. Category: documents. Preserve the original supplier statement binding observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Supplier statement binding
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. Additional module case: Supplier statement binding (documents): Resolve original outcome after lost receipt without creating another application; swapped creditor scope cannot qualify. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this supplier statement binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Statement attachment underlying creditor, currency and original invoice links required; same reported net cannot fix wrong links.
