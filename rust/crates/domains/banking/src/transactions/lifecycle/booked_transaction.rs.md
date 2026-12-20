<!-- Booked transaction; planned design only, no implementation claimed. -->

# Ownership

This file owns Booked transaction evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Booked Bank statement label must stay distinct from usable funds, settled provider funds and durable Accounting effects. Category: transactions / lifecycle. Preserve the original booked transaction observation identity independently of candidate or later status. Scope basis: qualified original transaction and recorded booking/value-date roles.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Booked transaction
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Additional module case: Booked transaction (transactions / lifecycle): Replace independent settlement evidence with a cleared label; do not infer settled, applied or posted. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this booked transaction observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Booked Bank statement label must stay distinct from usable funds, settled provider funds and durable Accounting effects.
