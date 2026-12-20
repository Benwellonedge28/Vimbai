<!-- Bank slip extraction binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Bank slip extraction binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

An extracted number is a provisional field tied to original bank-slip evidence, not a confirmed receipt or amount applied. Category: extraction. Preserve the original bank slip extraction binding observation identity independently of candidate or later status. Scope basis: original capture source and exact candidate/verified field distinction.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Bank slip extraction binding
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

**Proposed; NotRun.** Two equal-value rows with different original scoped identities remain distinct; repeating same import cannot double count. Invalid precision must stay explicit rather than round into acceptance. Additional module case: Bank slip extraction binding (extraction): Same-value rows with distinct scoped identities remain distinct; original import replay adds nothing and invalid precision stays explicit. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this bank slip extraction binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: An extracted number is a provisional field tied to original bank-slip evidence, not a confirmed receipt or amount applied.
