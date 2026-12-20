<!-- Interest reallocation; planned design only, no implementation claimed. -->

# Ownership

This file owns Interest reallocation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Ensure constituent identity, exact quantity, basis and separate posting states; sum check alone does not establish valid allocation. Category: reconstruction / adjustments. Preserve the original interest reallocation observation identity independently of candidate or later status. Scope basis: original register issue identity and target mapping.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Interest reallocation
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

**Proposed; NotRun.** Two share registers total the same units with different holder assignments. Block cutover and retain history unchanged until reconciled. Additional module case: Interest reallocation (reconstruction / adjustments): Swap equal holdings between scoped holders and reject migration. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this interest reallocation observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Ensure constituent identity, exact quantity, basis and separate posting states; sum check alone does not establish valid allocation.
