<!-- Rate selection policy; planned design only, no implementation claimed. -->

# Ownership

This file owns Rate selection policy evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Record the observed selection reason and source version; do not automatically turn the selected proposal into an authorized instruction. Category: foreign exchange / rates. Preserve the original rate selection policy observation identity independently of candidate or later status. Scope basis: ordered pair and original provider record.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Rate selection policy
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

**Proposed; NotRun.** USD 100 plus EUR 100 remain separate unless the intended view has a qualified rate of 1.20 USD/EUR; then USD 220 is a view only, not a conversion or hedge. Additional module case: Rate selection policy (foreign exchange / rates): Retain distinct USD and EUR originals after removing the approved view-rate evidence. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this rate selection policy observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Record the observed selection reason and source version; do not automatically turn the selected proposal into an authorized instruction.
