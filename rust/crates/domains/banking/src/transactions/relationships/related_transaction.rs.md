<!-- Related transaction; planned design only, no implementation claimed. -->

# Ownership

This file owns Related transaction evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Two equally qualified evidence options remain unresolved until original scope and independent association match. Category: transactions / relationships. Preserve the original related transaction observation identity independently of candidate or later status. Scope basis: qualified original transaction and recorded booking/value-date roles.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Related transaction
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

**Proposed; NotRun.** Two USD 30 statement rows share a reference; without independent distinguishing evidence no automatic choice is made. An existing accepted match prevents replay from assigning the same entry again. Additional module case: Related transaction (transactions / relationships): Keep two equally strong USD30 candidates unresolved. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this related transaction observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Two equally qualified evidence options remain unresolved until original scope and independent association match.
