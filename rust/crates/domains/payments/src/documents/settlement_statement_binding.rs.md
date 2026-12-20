<!-- Settlement statement binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement statement binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Separate provider-side settlement observation, invoice application, and posting. A computed or acknowledged status is provisional only. Category: documents. Preserve the original settlement statement binding observation identity independently of candidate or later status. Scope basis: original artifact identity and qualification state of extracted fields.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Settlement statement binding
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

**Proposed; NotRun.** Two equal-value rows with different original scoped identities remain distinct; repeating same import cannot double count. Invalid precision must stay explicit rather than round into acceptance. Additional module case: Settlement statement binding (documents): Same-value rows with distinct scoped identities remain distinct; original import replay adds nothing and invalid precision stays explicit. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this settlement statement binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Separate provider-side settlement observation, invoice application, and posting. A computed or acknowledged status is provisional only.
