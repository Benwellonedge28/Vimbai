<!-- Virtual account transaction; planned design only, no implementation claimed. -->

# Ownership

This file owns Virtual account transaction evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Use exact independently witnessed count and observed cut; an observation does not overwrite expected or recorded amount. Category: virtual accounts. Preserve the original virtual account transaction observation identity independently of candidate or later status.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Virtual account transaction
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Additional module case: Virtual account transaction (virtual accounts): Replace independent settlement evidence with a cleared label; do not infer settled, applied or posted. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this virtual account transaction observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Use exact independently witnessed count and observed cut; an observation does not overwrite expected or recorded amount.
