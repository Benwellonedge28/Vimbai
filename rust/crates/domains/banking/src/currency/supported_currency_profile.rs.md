<!-- Supported currency profile; planned design only, no implementation claimed. -->

# Ownership

This file owns Supported currency profile evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Preserve original denomination and validated directional conversion separately; rendered view cannot change source amount. Category: currency. Preserve the original supported currency profile observation identity independently of candidate or later status. Scope basis: original denomination and designated role.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Supported currency profile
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Additional module case: Supported currency profile (currency): Replace independent settlement evidence with a cleared label; do not infer settled, applied or posted. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this supported currency profile observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Preserve original denomination and validated directional conversion separately; rendered view cannot change source amount.
