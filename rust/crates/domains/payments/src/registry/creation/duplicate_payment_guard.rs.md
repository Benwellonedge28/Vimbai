<!-- Duplicate payment guard; planned design only, no implementation claimed. -->

# Ownership

This file owns Duplicate payment guard evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Administrative flag guards qualified identity from duplicate counting. Two equal original amounts remain independent when scoped IDs differ. Category: registry / creation. Preserve the original duplicate payment guard observation identity independently of candidate or later status. Scope basis: durable original observation ID and recorded outcome role.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Duplicate payment guard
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

**Proposed; NotRun.** Two equal-value rows with different original scoped identities remain distinct; repeating same import cannot double count. Invalid precision must stay explicit rather than round into acceptance. Additional module case: Duplicate payment guard (registry / creation): Same-value rows with distinct scoped identities remain distinct; original import replay adds nothing and invalid precision stays explicit. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this duplicate payment guard observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Administrative flag guards qualified identity from duplicate counting. Two equal original amounts remain independent when scoped IDs differ.
